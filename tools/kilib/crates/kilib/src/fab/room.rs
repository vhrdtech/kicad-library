//! Room for a real part's designator or Value on a board ([`Surroundings::on_body`], [`Surroundings::off_body`]).
//!
//! On a board the text stays on its own body at the largest size that fits there, down to [`TINY_SIZE`], so parts
//! of the same footprint with texts of the same length get the same label. Its ink keeps [`NEIGHBOUR_GAP_MIN`] from
//! every other part's Body drawing and courtyard on its side and from the texts of its kind placed before it
//! (designators and values keep their own [`Surroundings`]: they are shown one at a time). Only where the body holds
//! no clean spot at all, even at [`TINY_SIZE`], does it leave: into the part's own courtyard round the body, or onto
//! free board beside the courtyard, whichever holds it larger, never across its own Body drawing. Beside the
//! courtyard it also keeps [`EDGE_GAP`] from the board's edge and holes and [`LABEL_GAP_MIN`] from the texts placed,
//! and grows to [`NEAR_SIZE_MAX`] at most. It reads as its own part's: it sits beside a side of the courtyard (not
//! off a corner), within [`OWN_GAP_MAX`], and every other courtyard is [`NEIGHBOUR_RATIO`] times as far from its
//! middle. Where it fits nowhere clean, it sits on the body's centre, as large as stays clear of its neighbours, at
//! [`TINY_SIZE`] at least. The texts that stay on their bodies are placed first, so the ones that leave keep clear
//! of them.

use super::{
    EPS, MIN_SIZE, Placement, Prim, Rect, Shape, TINY_SIZE, centred, inside_polygon, place, place_where,
    segment_distance, sizes, tiny_sizes,
};
use crate::footprint::{Pt, turner};
use crate::sexpr::Node;

/// How far beside the courtyard the ink may reach.
pub(crate) const NEAR_REACH: f64 = 1.0;
/// The ink beside the courtyard stays this close to it, so it reads as the part's.
pub(crate) const OWN_GAP_MAX: f64 = 0.3;
/// The largest text beside the courtyard: larger, it would outweigh the small part it names.
pub(crate) const NEAR_SIZE_MAX: f64 = 0.6;
/// Room kept between the ink and another part's courtyard.
pub(crate) const NEIGHBOUR_GAP_MIN: f64 = 0.15;
/// Room kept between two designators moved out beside their parts.
pub(crate) const LABEL_GAP_MIN: f64 = 0.5;
/// Every other courtyard is at least this many times as far from the ink's middle as the part's own.
pub(crate) const NEIGHBOUR_RATIO: f64 = 3.0;
/// Room kept between the ink and the board's edge (Edge.Cuts, holes included), beyond its stroke.
pub(crate) const EDGE_GAP: f64 = 0.2;
/// Grid of the positions tried beside the courtyard.
const NEAR_STEP: f64 = 0.1;

/// A footprint's frame on the board: its origin and angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frame {
    origin: Pt,
    phi: f64,
}

impl Frame {
    pub(crate) fn of(node: &Node) -> Frame {
        let at = node.child("at");
        let n = |i: usize| at.and_then(|a| super::num(a.items().get(i))).unwrap_or(0.0);
        Frame { origin: (n(1), n(2)), phi: n(3) }
    }

    fn to_board(self, p: Pt) -> Pt {
        turner(self.origin, self.phi)(p)
    }

    /// The inverse of [`Frame::to_board`].
    fn to_local(self, p: Pt) -> Pt {
        let (sin, cos) = self.phi.to_radians().sin_cos();
        let (dx, dy) = (p.0 - self.origin.0, p.1 - self.origin.1);
        (dx * cos - dy * sin, dx * sin + dy * cos)
    }

    /// A box of this frame as the corners of the same box in `other`'s.
    fn rect_into(self, r: &Rect, other: Frame) -> Vec<Pt> {
        r.corners().into_iter().map(|c| other.to_local(self.to_board(c))).collect()
    }
}

/// A part's boxes in its own frame.
#[derive(Debug, Clone, Copy)]
struct Outline {
    idx: usize,
    frame: Frame,
    back: bool,
    /// The Body layer's drawing's box, else the fab body's.
    body: Rect,
    courtyard: Option<Rect>,
    /// The courtyard, else the body: what text beside the part keeps near.
    outline: Rect,
}

/// What lies round the parts of a board: their outlines, its edge, and the texts placed so far.
#[derive(Debug, Clone)]
pub(crate) struct Surroundings {
    outlines: Vec<Outline>,
    /// Edge.Cuts in board coordinates, each line with its stroke.
    edge: Vec<Prim>,
    /// The ink boxes of the texts placed so far, each in its part's frame, with the side it is on.
    placed: Vec<(bool, Frame, Rect)>,
}

/// A shape's outline in its own frame: the courtyard, else the body.
fn outline_of(shape: &Shape) -> Rect {
    shape.courtyard.unwrap_or(shape.body)
}

/// How far the point is from the polygon `pts`, 0 inside it.
fn point_gap(p: Pt, pts: &[Pt]) -> f64 {
    if inside_polygon(p, pts) {
        return 0.0;
    }
    (0..pts.len()).map(|i| segment_distance(p, pts[i], pts[(i + 1) % pts.len()])).fold(f64::INFINITY, f64::min)
}

/// The ink `r` sits beside a side of `own`, not off a corner: within [`OWN_GAP_MAX`] of it, and alongside it for at
/// least half the shorter of the two spans.
fn beside(own: &Rect, r: &Rect) -> bool {
    let along =
        |lo0: f64, hi0: f64, lo1: f64, hi1: f64| hi0.min(hi1) - lo0.max(lo1) >= 0.5 * (hi0 - lo0).min(hi1 - lo1) - EPS;
    own.gap(r) <= OWN_GAP_MAX + EPS && (along(own.x0, own.x1, r.x0, r.x1) || along(own.y0, own.y1, r.y0, r.y1))
}

fn bounds(pts: &[Pt]) -> Option<Rect> {
    Rect::of_points(pts.iter().copied())
}

/// How far round a part what its text keeps clear of is gathered: [`NEAR_REACH`] round the farthest it may go.
fn reach(shape: &Shape) -> Rect {
    outline_of(shape).expand(2.0 * NEAR_REACH)
}

/// `shape` with its text kept inside `region`, off its own drawing, its Body drawing and `crowd`.
fn with_obstacles(shape: &Shape, region: Rect, crowd: &[Prim]) -> Shape {
    let mut graphics = shape.graphics.clone();
    graphics.extend(shape.body_lines.iter().cloned());
    graphics.extend(crowd.iter().cloned());
    Shape { region, graphics, ..shape.clone() }
}

impl Surroundings {
    /// Reads the board's Edge.Cuts (its own and its footprints') and takes `parts`: each footprint's index, frame
    /// and shape.
    pub(crate) fn read<'a>(pcb: &Node, parts: impl IntoIterator<Item = (usize, Frame, &'a Shape)>) -> Surroundings {
        let on_edge = |g: &&Node| g.value("layer") == Some("Edge.Cuts");
        let mut edge: Vec<Prim> = pcb
            .items()
            .iter()
            .filter(|g| g.head().is_some_and(|h| h.starts_with("gr_")))
            .filter(on_edge)
            .flat_map(|g| super::graphic_prims(g, super::stroke_width(g)))
            .collect();
        for fp in pcb.children("footprint") {
            let frame = Frame::of(fp);
            for g in fp.items().iter().filter(|g| super::is_graphic(g)).filter(on_edge) {
                edge.extend(
                    super::graphic_prims(g, super::stroke_width(g))
                        .into_iter()
                        .map(|p| map_prim(&p, |q| frame.to_board(q))),
                );
            }
        }
        let outlines = parts
            .into_iter()
            .map(|(idx, frame, s)| Outline {
                idx,
                frame,
                back: s.back,
                body: super::prims_box(&s.body_lines).unwrap_or(s.body),
                courtyard: s.courtyard,
                outline: outline_of(s),
            })
            .collect();
        Surroundings { outlines, edge, placed: Vec::new() }
    }

    /// The point lies inside the board's edge (an odd number of edge lines to its right, outside every hole); any
    /// point does on a board without Edge.Cuts.
    fn on_board(&self, p: Pt) -> bool {
        if self.edge.is_empty() {
            return true;
        }
        let mut inside = false;
        for g in &self.edge {
            match g {
                Prim::Seg { a, b, .. } => {
                    if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                        inside = !inside;
                    }
                }
                Prim::Ring { c, r, .. } => {
                    if (p.0 - c.0).hypot(p.1 - c.1) < *r {
                        inside = !inside;
                    }
                }
                Prim::Area(_) => {}
            }
        }
        inside
    }

    /// What text of part `idx` (in `frame`, on side `back`) keeps clear of within `area`: the other parts' Body
    /// and courtyard boxes on its side, `part_gap` round them, and the texts of its kind placed so far, `label_gap`
    /// round them.
    fn crowd(&self, idx: usize, frame: Frame, back: bool, area: Rect, (part_gap, label_gap): (f64, f64)) -> Vec<Prim> {
        let near = |pts: &[Pt]| bounds(pts).is_some_and(|b| b.overlaps(&area));
        let parts = self
            .outlines
            .iter()
            .filter(|o| o.idx != idx && o.back == back)
            .flat_map(|o| [Some(o.body), o.courtyard].into_iter().flatten().map(|r| (o.frame, r, part_gap)));
        let labels = self.placed.iter().filter(|(b, _, _)| *b == back).map(|&(_, f, r)| (f, r, label_gap));
        parts
            .chain(labels)
            .map(|(f, r, gap)| f.rect_into(&r.expand(gap), frame))
            .filter(|pts| near(pts))
            .map(Prim::Area)
            .collect()
    }

    /// Where part `idx` (in `frame`) shows its designator or Value on its own body: the largest size from the
    /// shape's maximum down to [`TINY_SIZE`] whose ink keeps clear of the other parts' Body and courtyard boxes on its
    /// side and of the texts of its kind placed so far. `None` where the body holds no clean spot at all; else the
    /// texts that choose after it keep clear of it.
    pub(crate) fn on_body(&mut self, idx: usize, frame: Frame, shape: &Shape) -> Option<Placement> {
        let crowd = self.crowd(idx, frame, shape.back, reach(shape), (NEIGHBOUR_GAP_MIN, NEIGHBOUR_GAP_MIN));
        let s = with_obstacles(shape, shape.region, &crowd);
        let p = place(&s, &sizes(shape.size_max)).or_else(|| place(&s, &tiny_sizes(TINY_SIZE)))?;
        self.keep(frame, shape, p);
        Some(p)
    }

    /// Where part `idx` (in `frame`) shows text its body holds nowhere clean ([`Surroundings::on_body`]): the larger
    /// of what fits in its own courtyard round the body and beside the courtyard (at most [`NEAR_SIZE_MAX`]), the
    /// courtyard on a tie, down to [`TINY_SIZE`] either way. The ink keeps clear of the other parts' Body and
    /// courtyard boxes on its side, of the texts of its kind placed so far, and of its own Body drawing: it never
    /// straddles its own body. Where neither holds it, it sits on the body's centre, not clean
    /// ([`unfitted_clear`]). The texts that choose after it keep clear of it.
    pub(crate) fn off_body(&mut self, idx: usize, frame: Frame, shape: &Shape) -> Placement {
        let area = reach(shape);
        let crowd = self.crowd(idx, frame, shape.back, area, (NEIGHBOUR_GAP_MIN, NEIGHBOUR_GAP_MIN));
        let all: Vec<f64> = sizes(shape.size_max).into_iter().chain(tiny_sizes(TINY_SIZE)).collect();
        let courtyard = shape.courtyard.and_then(|c| place(&with_obstacles(shape, c, &crowd), &all));
        let near: Vec<f64> = all.iter().copied().filter(|&s| s <= NEAR_SIZE_MAX + EPS).collect();
        let region = outline_of(shape).expand(NEAR_REACH);
        let beside = self.beside(idx, frame, shape, &with_obstacles(shape, region, &[]), &near);
        let p = match (courtyard, beside) {
            (Some(c), Some(b)) if b.size > c.size + EPS => b,
            (c, b) => c.or(b).unwrap_or_else(|| {
                let crowd = self.crowd(idx, frame, shape.back, area, (0.0, 0.0));
                unfitted_clear(shape, &crowd)
            }),
        };
        self.keep(frame, shape, p);
        p
    }

    /// Takes text placed at `p` on the part in `frame`: the texts that choose after it keep clear of its ink.
    fn keep(&mut self, frame: Frame, shape: &Shape, p: Placement) {
        self.placed.push((shape.back, frame, shape.text_rect(p.x, p.y, p.angle, p.size)));
    }

    /// The largest of `near` that fits beside part `idx`'s courtyard (`s`: its shape round it, its own drawing in
    /// the way): within [`OWN_GAP_MAX`] of a side, clear of the crowd ([`LABEL_GAP_MIN`] from the texts placed),
    /// [`EDGE_GAP`] from the board's edge, every other outline [`NEIGHBOUR_RATIO`] times as far from its middle.
    fn beside(&self, idx: usize, frame: Frame, shape: &Shape, s: &Shape, near: &[f64]) -> Option<Placement> {
        let own = outline_of(shape);
        let area = s.region.expand(NEAR_REACH);
        let mut s = s.clone();
        s.graphics.extend(self.crowd(idx, frame, shape.back, area, (NEIGHBOUR_GAP_MIN, LABEL_GAP_MIN)));
        s.graphics.extend(
            self.edge
                .iter()
                .map(|g| map_prim(&widened(g, EDGE_GAP), |p| frame.to_local(p)))
                .filter(|g| bounds(&g.points()).is_some_and(|b| b.overlaps(&s.region))),
        );
        let others: Vec<Vec<Pt>> = self
            .outlines
            .iter()
            .filter(|o| o.idx != idx && o.back == shape.back)
            .map(|o| o.frame.rect_into(&o.outline, frame))
            .filter(|pts| bounds(pts).is_some_and(|b| b.overlaps(&area)))
            .collect();
        let ok = |r: &Rect| {
            let c = r.center();
            let mine = own.distance_to(c);
            beside(&own, r)
                && others.iter().all(|o| point_gap(c, o) >= NEIGHBOUR_RATIO * mine - EPS)
                && self.on_board(frame.to_board(c))
        };
        place_where(&s, near, NEAR_STEP, ok)
    }
}

/// Text that fits nowhere clean: centred on its body, along it or across, at the largest size from
/// [`MIN_SIZE`] down to [`TINY_SIZE`] whose ink stays clear of `crowd`; else along it at
/// [`TINY_SIZE`]. Not clean either way.
fn unfitted_clear(shape: &Shape, crowd: &[Prim]) -> Placement {
    let along = shape.along();
    let across = if along == 0.0 { shape.vertical() } else { 0.0 };
    let clear = |p: &Placement| {
        let r = shape.text_rect(p.x, p.y, p.angle, p.size);
        !crowd.iter().any(|g| g.hits(&r))
    };
    std::iter::once(MIN_SIZE)
        .chain(tiny_sizes(TINY_SIZE))
        .flat_map(|size| [along, across].map(|angle| centred(shape, angle, size)))
        .find(clear)
        .unwrap_or_else(|| centred(shape, along, TINY_SIZE))
}

/// A drawing primitive with each point mapped by `f` (a turn, a shift: its strokes and radii stay).
fn map_prim(p: &Prim, f: impl Fn(Pt) -> Pt) -> Prim {
    match p {
        Prim::Seg { a, b, hw } => Prim::Seg { a: f(*a), b: f(*b), hw: *hw },
        Prim::Ring { c, r, hw } => Prim::Ring { c: f(*c), r: *r, hw: *hw },
        Prim::Area(pts) => Prim::Area(pts.iter().map(|&q| f(q)).collect()),
    }
}

/// A line's stroke widened by `by` on each side.
fn widened(p: &Prim, by: f64) -> Prim {
    match p {
        Prim::Seg { a, b, hw } => Prim::Seg { a: *a, b: *b, hw: hw + by },
        Prim::Ring { c, r, hw } => Prim::Ring { c: *c, r: *r, hw: hw + by },
        Prim::Area(pts) => Prim::Area(pts.clone()),
    }
}
