//! Body and Xray across the library: both come from the same 3D model, so every Xray edge lies inside the Body
//! box. A Body drawn turned or shifted against the pads leaves the Xray, which follows the model, outside it.

use std::path::{Path, PathBuf};

use kilib::footprint::{self, Rect};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

/// How far an Xray edge may reach past the Body box: the projections round curves differently.
const SLACK_MAX: f64 = 0.35;

/// Dual lands whose Body is one variant's outline and whose Xray is the other variant's model.
const DUAL_LANDS: [&str; 2] = [
    "LQFP-48_UFQFPN-48_7x7mm_P0.5mm_PasteUFQFPN_ThermalVias0.4x0.2mm",
    "LQFP-48_UFQFPN-48_7x7mm_P0.5mm_PasteUFQFPN_ThermalVias0.6x0.3mm",
];

fn layer_box(fp: &footprint::Footprint, layer: &str) -> Option<Rect> {
    fp.on(layer).filter_map(footprint::Graphic::bbox).reduce(|a, b| a.union(&b))
}

#[test]
fn every_xray_lies_inside_its_body() {
    let mut checked = 0;
    let mut outside = Vec::new();
    for lib in std::fs::read_dir(repo().join("footprints")).unwrap().filter_map(Result::ok) {
        for file in std::fs::read_dir(lib.path()).unwrap().filter_map(Result::ok) {
            let path = file.path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            if path.extension().is_none_or(|e| e != "kicad_mod") || DUAL_LANDS.contains(&name.as_str()) {
                continue;
            }
            let fp = footprint::read(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let (Some(body), Some(xray)) = (layer_box(&fp, "User.5"), layer_box(&fp, "User.7")) else {
                continue;
            };
            checked += 1;
            let past = (body.x0 - xray.x0).max(body.y0 - xray.y0).max(xray.x1 - body.x1).max(xray.y1 - body.y1);
            if past > SLACK_MAX {
                outside.push(format!("{}: {past:.2} mm", path.strip_prefix(repo()).unwrap().display()));
            }
        }
    }
    assert!(checked > 100, "{checked} footprints with Body and Xray");
    assert!(outside.is_empty(), "Xray reaches past Body:\n{}", outside.join("\n"));
}
