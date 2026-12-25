use std::{fs, path::Path};
use crate::utils::get_config_dir;
use crate::utils::fs_ops::{backup_dir};
use crate::utils::embedded_assets::{get_embedded_asset_str, get_embedded_config_str};

pub fn reset_config() -> Result<(), Box<dyn std::error::Error>> {
    let config_dir_path = get_config_dir()?;

    if config_dir_path.exists() {
        let backup_path = backup_dir(&config_dir_path)?;
        println!("Backed up old config to: {}", backup_path.display());
    }

    fs::create_dir_all(&config_dir_path)?;
    println!("Created fresh config directory at: {}", config_dir_path.display());

    reset_css(&config_dir_path)?;
    println!("Reset CSS to default.");

    reset_hypremoji_rule_for_hyprland(&config_dir_path)?;
    println!("Reset Hyprland rule to default.");

    let config_json = get_embedded_config_str("config.json")?;
    fs::write(config_dir_path.join("config.json"), config_json)?;
    println!("Reset app config to default.");

    println!("Hypremoji configuration has been reset to default.");
    println!(
        "Note: this does NOT touch your hyprland.lua/hyprland.conf. \
         Run `hypremoji setup-hyprland` if you need to (re)wire it in."
    );
    Ok(())
}

pub fn reset_css(config_dir_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let css_content = get_embedded_asset_str("style.css")?;
    fs::write(config_dir_path.join("style.css"), css_content)?;
    Ok(())
}

pub fn reset_hypremoji_rule_for_hyprland(
    config_dir_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let conf_content = get_embedded_config_str("hypremoji.conf")?;
    fs::write(config_dir_path.join("hypremoji.conf"), conf_content)?;

    let lua_content = get_embedded_config_str("hypremoji.lua")?;
    fs::write(config_dir_path.join("hypremoji.lua"), lua_content)?;

    Ok(())
}
