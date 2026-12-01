use super::{ImageOptions, SessionAssets, is_data_url};
use crate::{rich::RichContentId, ui_ast::UiAst};

impl SessionAssets {
    /// Data URLs can be megabytes. Intern them before serialising the HTTP
    /// AST. The small source reference still uses the usual frontend hash.
    #[cfg(feature = "web")]
    pub fn for_web(ast: &mut UiAst, options: &ImageOptions) -> Self {
        let mut assets = Self::build(ast, options);
        if let Some(rich) = assets.rich.as_mut() {
            super::sources::rewrite(ast, |src| {
                if !is_data_url(src) {
                    return None;
                }
                let original = RichContentId::from_source("image", src);
                let reference = format!("embedded:{}", original.0);
                if let Some(asset) = rich.remove(&original) {
                    let id = RichContentId::from_source("image", &reference);
                    if let Some(image) = assets.files.remove(&original) {
                        assets.files.insert(id.clone(), image);
                    }
                    rich.insert(id, asset);
                }
                Some(reference)
            });
        }
        assets
    }
}
