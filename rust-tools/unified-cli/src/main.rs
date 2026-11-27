use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Cell, Color, Table};
use owo_colors::OwoColorize;
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize)]
struct Config {
    commands: Vec<CommandItem>,
}

#[derive(Deserialize)]
struct CommandItem {
    name: String,
    category: String,
    description: String,
}

fn run_shell(cmd: &str) {
    println!("{} {}", "⚡ Running:".bright_cyan().bold(), cmd.bright_white());
    let status = Command::new("bash").arg("-c").arg(cmd).status();
    if let Err(e) = status {
        eprintln!("{} {}", "Error executing command:".red().bold(), e);
    }
}

fn show_grview(filter: Option<&str>) {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".dotfiles/commands.toml");

    let content = fs::read_to_string(&path).expect("Could not read ~/.dotfiles/commands.toml");
    let config: Config = toml::from_str(&content).expect("Invalid TOML in commands.toml");

    println!("\n  {} {}\n", "⚡".bright_yellow(), "UNIFIED SYSTEM COMMANDS".bold().bright_cyan());

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec![
            Cell::new("Command").fg(Color::Green),
            Cell::new("Category").fg(Color::Magenta),
            Cell::new("What It Does").fg(Color::White),
        ]);

    for cmd in config.commands {
        if let Some(f) = filter {
            if cmd.category.to_lowercase() != f.to_lowercase() {
                continue;
            }
        }
        table.add_row(vec![
            Cell::new(cmd.name).fg(Color::Cyan),
            Cell::new(cmd.category).fg(Color::Yellow),
            Cell::new(cmd.description),
        ]);
    }

    println!("{table}\n");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let invoked_as = Path::new(&args)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("grview");

    let arg1 = args.get(1).map(|s| s.as_str());

    match invoked_as {
        "grview" => show_grview(arg1),

        "synkora" => run_shell(
            "cd ~/.dotfiles && git pull && paru -Syu && home-manager switch --flake ~/.dotfiles/nix 2>/dev/null || nix-channel --update",
        ),

        "vexpurge" => run_shell(
            "nix-collect-garbage -d && paru -Sc --noconfirm",
        ),

        "gitloom" => {
            let msg = arg1.unwrap_or("Update Unified-Commands");
            run_shell(&format!(
                "cd ~/.dotfiles && git add . && git commit -m \"{}\" && git push",
                msg
            ));
        }

        "chromix" => {
            let theme = arg1.unwrap_or("default");
            println!("{} Switching theme to: {}", "🎨".bright_magenta(), theme.bold());
            run_shell(&format!("~/.dotfiles/scripts/set-theme.sh {}", theme));
        }

        "fluxion" => run_shell("pkill eww; eww daemon && eww open-many bar home-widget"),

        "aegislock" => {
            let mode = arg1.unwrap_or("chill");
            println!("{} Setting lockscreen mode: {}", "🔒".bright_yellow(), mode.bold());
            run_shell(&format!("echo '{}' > ~/.cache/aegislock_mode", mode));
        }

        "overvolt" => run_shell(
            "echo performance | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor > /dev/null && echo high | sudo tee /sys/class/drm/card*/device/power_dpm_force_performance_level > /dev/null && echo '🔥 AMD Ryzen + RX 6600 XT set to PERFORMANCE'",
        ),

        "zenith" => run_shell(
            "echo powersave | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor > /dev/null && echo low | sudo tee /sys/class/drm/card*/device/power_dpm_force_performance_level > /dev/null && echo '🍃 AMD Ryzen + RX 6600 XT set to ECO / POWERSAVE'",
        ),

        "equil" => run_shell(
            "echo schedutil | sudo tee /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor > /dev/null && echo auto | sudo tee /sys/class/drm/card*/device/power_dpm_force_performance_level > /dev/null && echo '⚖️ AMD Ryzen + RX 6600 XT reset to NORMAL (stock balanced)'",
        ),

        "pulsora" => run_shell(
            "echo '--- CPU & GPU ---' && sensors | grep -E 'Tctl|edge|junction|PPT' && echo '--- NIX STORE SIZE ---' && du -sh /nix/store 2>/dev/null || echo 'Nix not installed yet'",
        ),

        "varse" => {
            let editor = env::var("EDITOR").unwrap_or_else(|_| "nvim".to_string());
            let target = match arg1 {
                Some("home") => "~/.dotfiles/nix/home.nix",
                Some("wm") => "~/.config/hypr/hyprland.conf",
                Some("ui") => "~/.config/eww/eww.yuck",
                Some("cmds") => "~/.dotfiles/commands.toml",
                _ => "~/.dotfiles",
            };
            run_shell(&format!("{} {}", editor, target));
        }

        _ => show_grview(None),
    }
}
