use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

use crate::rich::{ImageData, ImageError, RichAsset, RichContentId, collect_assets};
use crate::ui_ast::build_ui_ast;

const PNG: &[u8] = include_bytes!("../../../examples/rich-content-images/line.png");

fn image(src: &str, alt: &str) -> Value {
    json!({"type": "image", "src": src, "alt": alt})
}

#[test]
fn one_data_image_serves_multiple_labels_while_host_sources_fail_independently() {
    let source = format!(
        "data:application/octet-stream;base64,{}",
        STANDARD.encode(PNG)
    );
    let remote = "https://example.com/chart.png";
    let mut field = json!({
        "type": "string", "enum": ["line","bars"], "x-control": "radio",
        "x-content": image(&source, "Overview"),
        "x-options": [{"content": image(&source,"Line")},{"content": image(remote,"Bars")}],
    });
    let schema = |field: &Value| json!({"type":"object","properties":{"plot":field}});
    let ast = build_ui_ast(&schema(&field)).unwrap();
    let assets = collect_assets(&ast).unwrap();
    assert_eq!(assets.len(), 2);
    let id = |src| RichContentId::from_source("image", src);
    let RichAsset::Image {
        mime,
        width,
        height,
        data: ImageData::Inline(uri),
    } = &assets[&id(&source)]
    else {
        panic!("expected a portable raster")
    };
    assert_eq!((mime.as_str(), *width, *height), ("image/png", 320, 160));
    assert_eq!(
        STANDARD
            .decode(uri.strip_prefix("data:image/png;base64,").unwrap())
            .unwrap(),
        PNG
    );
    assert!(matches!(
        assets[&id(remote)],
        RichAsset::Failed {
            image_error: Some(ImageError::RemoteDisabled),
            ..
        }
    ));
    field["x-control"] = json!("segmented");
    assert!(build_ui_ast(&schema(&field)).is_err());
    field.as_object_mut().unwrap().remove("x-content");
    assert!(build_ui_ast(&schema(&field)).is_err());
    field["x-control"] = json!("radio");
    field["x-options"][0]["content"]["alt"] = json!("  ");
    assert!(build_ui_ast(&schema(&field)).is_err());
}

#[test]
fn image_size_limits_apply_to_each_figure_and_to_unique_figures_in_a_session() {
    use crate::rich::images::ImageResolver;
    use crate::rich::images::resolver::raster_pixels;
    assert_eq!(raster_pixels(320, 160, 64_000_000), Ok(51_200));
    assert_eq!(
        raster_pixels(100_000, 100_000, 64_000_000),
        Err(ImageError::PixelLimit {
            limit_pixels: 16_000_000
        })
    );
    let mut images = ImageResolver::new(&Default::default());
    let svg = |side, title| {
        format!(
            "data:image/svg+xml,<svg width='{side}' height='{side}'><title>{title}</title></svg>"
        )
    };
    let oversized = svg(5000, 0);
    assert!(matches!(
        images.resolve(&oversized),
        Err(crate::rich::ImageError::PixelLimit { .. })
    ));
    let first = svg(4000, 0);
    assert!(images.resolve(&first).is_ok());
    assert!(images.resolve(&first).is_ok());
    for index in 1..4 {
        assert!(images.resolve(&svg(4000, index)).is_ok());
    }
    assert!(matches!(
        images.resolve(&svg(1, 9)),
        Err(crate::rich::ImageError::PixelLimit { .. })
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn remote_image_policy_accepts_only_public_unicast_addresses() {
    use crate::rich::images::native::public_address;
    for (address, allowed) in [
        ("127.0.0.1", false),
        ("10.0.0.1", false),
        ("169.254.1.1", false),
        ("100.64.0.1", false),
        ("::1", false),
        ("::ffff:127.0.0.1", false),
        ("2002::1", false),
        ("2001:0::1", false),
        ("8.8.8.8", true),
        ("2001:4860:4860::8888", true),
    ] {
        assert_eq!(
            public_address(address.parse().unwrap()),
            allowed,
            "{address}"
        );
    }
}

/// This opt-in contract uses a content-addressed fixture on the project's public origin.
#[cfg(all(feature = "web", not(target_arch = "wasm32")))]
#[test]
#[ignore = "requires public HTTPS connectivity; exercised by hosted CI"]
fn opted_in_public_image_matches_repository_fixture() {
    let src = "https://raw.githubusercontent.com/YuniqueUnic/schemaui/c096ba4438c2424b8a6ae95fcc5d75a7c8f2579f/docs/web.mix.png";
    let schema = json!({"type":"object","properties":{"screenshot":{"type":"string","x-content":image(src,"Web form")}}});
    let snapshot = crate::precompile::web::build_session_snapshot_with_images(
        &schema,
        None,
        &crate::rich::ImageOptions {
            allow_remote: true,
            ..Default::default()
        },
    )
    .unwrap();
    let assets = snapshot.rich.unwrap();
    let asset = &assets[&RichContentId::from_source("image", src)];
    let RichAsset::Image {
        mime,
        width,
        height,
        data: ImageData::Inline(url),
    } = asset
    else {
        panic!("public image did not resolve: {asset:?}")
    };
    assert_eq!((mime.as_str(), *width, *height), ("image/png", 2780, 1646));
    let bytes = STANDARD
        .decode(url.strip_prefix("data:image/png;base64,").unwrap())
        .unwrap();
    // Update the pinned revision when replacing the project screenshot.
    assert!(
        bytes.as_slice() == include_bytes!("../../../docs/web.mix.png"),
        "the published screenshot bytes changed"
    );
}
