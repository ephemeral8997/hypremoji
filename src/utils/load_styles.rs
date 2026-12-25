use std::path::PathBuf;
use gtk::{gdk::Display, CssProvider};
use crate::utils::{get_config_dir, reset_css, embedded_assets::get_embedded_asset_str};

pub fn load_css(custom_css_path: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let provider = CssProvider::new();

    if let Some(custom_path) = custom_css_path {
        let path = PathBuf::from(custom_path);
        if !path.exists() {
            return Err(format!("CSS file not found: {}", path.display()).into());
        }
        provider.load_from_path(&path);
    } else {
        let config_dir_path = get_config_dir()?;
        let user_main_css_path = config_dir_path.join("style.css");

        if !user_main_css_path.exists() {
            let _ = reset_css(&config_dir_path);
        }

        if user_main_css_path.exists() {
            provider.load_from_path(&user_main_css_path);
        } else {
            let default_css = get_embedded_asset_str("style.css")?;
            provider.load_from_string(default_css);
        }
    }

    gtk::style_context_add_provider_for_display(
        &Display::default().ok_or("No display found")?,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    Ok(())
}
