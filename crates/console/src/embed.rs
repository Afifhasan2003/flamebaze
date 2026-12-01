use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../ui/dist/flamebaze-ui/browser/"]
pub struct Asset;
