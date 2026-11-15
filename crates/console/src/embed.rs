use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../ui/dist/flamebase-ui/browser/"]
pub struct Asset;
