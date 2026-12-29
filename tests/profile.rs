use svb_rs::decode;
const TEST: &[u8] = include_bytes!("../fixtures/v01-icon.svb");
#[test]
fn reads_reference_icon() {
    let scene = decode(TEST).unwrap();
    assert_eq!((scene.width, scene.height), (24, 24));
    assert_eq!(scene.title, "Map pin");
    assert_eq!(scene.description, "Reference vector");
    assert_eq!(scene.generator.as_deref(), Some("svb-cli/0.2.1"));
}
#[test]
fn rejects_unsupported_gradient() {
    assert!(decode(include_bytes!("unsupported/v02-gradient.svb")).is_err());
}
#[test]
fn translated_templates_preserve_local_transform() {
    let scene = decode(include_bytes!("../fixtures/offset.svb")).unwrap();
    assert_eq!(scene.layer_count(), 2);
    let px = scene.render(160).unwrap();
    assert_eq!((px.width(), px.height()), (160, 64));
    for y in 0..64 {
        for x in 0..160 {
            let inside = (6..22).contains(&y) && ((10..34).contains(&x) || (70..94).contains(&x));
            assert_eq!(
                px.pixel(x, y).unwrap().alpha(),
                if inside { 255 } else { 0 }
            );
        }
    }
}
#[test]
fn instance_chain_resumes_after_full_matrix() {
    let scene = decode(include_bytes!("../fixtures/mixed.svb")).unwrap();
    let px = scene.render(160).unwrap();
    assert_eq!(scene.layer_count(), 4);
    for (x, y) in [(0, 0), (18, 8), (85, 23), (32, 48)] {
        assert_eq!(px.pixel(x, y).unwrap().alpha(), 255, "{x} {y}");
    }
}
#[test]
fn rejects_nested_and_missing_templates() {
    let nested = [
        83, 86, 66, 2, 16, 8, 8, 1, 6, 8, 1, 1, 1, 8, 1, 0, 0, 0, 2, 6, 1, 8, 1, 0, 0, 0,
    ];
    assert!(decode(&nested).is_err());
    let missing = [83, 86, 66, 2, 0, 8, 8, 1, 2, 6, 1, 8, 1, 0, 0, 0];
    assert!(decode(&missing).is_err());
}
#[test]
fn rejects_every_truncated_prefix() {
    for i in 0..TEST.len() {
        assert!(decode(&TEST[..i]).is_err(), "accepted prefix {i}")
    }
}
#[test]
fn rejects_wrong_profile() {
    for (i, v) in [(0, 0), (3, 3), (4, 0x10), (4, 0x20), (4, 0x40)] {
        let mut input = TEST.to_owned();
        input[i] = v;
        assert!(decode(&input).is_err())
    }
    let mut bytes = TEST.to_vec();
    bytes.push(0);
    assert!(decode(&bytes).is_err());
    assert!(decode(b"SVB\x02\x00\xff\xff\xff\xff\xff\xff\xff").is_err());
}
#[test]
fn opaque_red_rectangle_inline() {
    // Plain v2, one 8x8 rectangle with inline style, no metadata.
    let data = [
        83, 86, 66, 2, 0, 8, 8, 1, 2, 12, 1, 33, 1, 255, 0, 0, 0, 0, 8, 8, 0, 0,
    ];
    let scene = decode(&data).unwrap();
    assert!(scene.generator.is_none());
    assert_eq!(scene.render(8).unwrap().data(), [255, 0, 0, 255].repeat(64));
}
#[test]
fn enforces_target_bounds() {
    let scene = decode(TEST).unwrap();
    assert!(scene.render(0).is_err());
    assert!(scene.render(4097).is_err());
    let px = scene.render(120).unwrap();
    assert_eq!(px.data().len(), 120 * 120 * 4);
    assert_eq!(px.data(), scene.render(120).unwrap().data());
}
#[test]
fn compare_to_svg() {
    for file in std::fs::read_dir("fixtures").unwrap() {
        let p = file.unwrap().path();
        if p.extension().is_none_or(|v| v != "svb") {
            continue;
        }
        let scene = decode(&std::fs::read(&p).unwrap()).unwrap();
        let svg = std::fs::read(p.with_extension("svg")).unwrap();
        let tree = resvg::usvg::Tree::from_data(&svg, &Default::default()).unwrap();
        for side in [96, 160, 512] {
            let image = scene.render(side).unwrap();
            let mut expected = svb_rs::Pixmap::new(image.width(), image.height()).unwrap();
            let scale = side as f32 / tree.size().width().max(tree.size().height());
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(scale, scale),
                &mut expected.as_mut(),
            );
            let sum: u64 = image
                .data()
                .iter()
                .zip(expected.data())
                .map(|(a, b)| a.abs_diff(*b) as u64)
                .sum();
            let mae = sum as f64 / image.data().len() as f64;
            assert!(mae < 2.0, "{p:?} @ {side}: MAE {mae}");
        }
    }
}
