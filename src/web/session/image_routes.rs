use super::SharedState;
use crate::rich::{ImageData, RichAsset, RichContentId, images::SessionAssets};
use anyhow::Result;
use axum::{
    body::{Body, Bytes},
    extract::{Path, State},
    http::{Response, StatusCode, header},
    response::IntoResponse,
};

pub(super) fn scope_urls(assets: &mut SessionAssets) -> Result<()> {
    if assets.files.is_empty() {
        return Ok(());
    }
    #[cfg(target_arch = "wasm32")]
    anyhow::bail!("Live image sessions require a native host");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut random = [0; 16];
        getrandom::fill(&mut random).map_err(|error| {
            anyhow::anyhow!("Cannot obtain OS entropy for the image session: {error}")
        })?;
        let session = format!("{:032x}", u128::from_be_bytes(random));
        if let Some(rich) = &mut assets.rich {
            for (id, asset) in rich {
                if let RichAsset::Image {
                    data: ImageData::Url(url),
                    ..
                } = asset
                {
                    *url = asset_path(&session, id);
                }
            }
        }
        Ok(())
    }
}

fn asset_path(session: &str, id: &RichContentId) -> String {
    format!("/api/v1/assets/{session}/{}", id.0)
}

pub(super) async fn get_image(
    State(state): State<SharedState>,
    Path((session, id)): Path<(String, String)>,
) -> Response<Body> {
    let id = RichContentId(id);
    let declared = state.rich.as_ref().and_then(|rich| rich.get(&id));
    if !matches!(declared,Some(RichAsset::Image {data:ImageData::Url(url),..}) if *url == asset_path(&session,&id))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(image) = state.asset_provider.declared_image(&id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    Response::builder()
        .header(header::CONTENT_TYPE, image.mime)
        .header(header::CACHE_CONTROL, "private, max-age=86400, immutable")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(Body::from(Bytes::from_owner(image.bytes)))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
