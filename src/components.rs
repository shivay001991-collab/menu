pub mod layout {
    use serde_json::{json, Value};
    const PURPLE: u32 = 0x9B6BDB;

    fn text(s: &str) -> Value { json!({"type":10,"content":s}) }
    fn separator() -> Value { json!({"type":14,"divider":true,"spacing":1}) }

    pub fn home_components() -> Vec<Value> {
        vec![json!({
            "type":17, "accent_color":PURPLE,
            "components":[
                text("# 🌙 MOON"),
                text("-# PREMIUM MUSIC EXPERIENCE"),
                separator(),
                text("## Welcome to MOON\nExperience seamless playback, powerful controls and a beautiful music experience for your community."),
                separator(),
                text("### ✦ QUICK START\n`/play` — Play your favourite music\n`/queue` — View queue\n`/pause` — Pause playback\n`/resume` — Resume playback\n`/help` — Explore commands"),
                separator(),
                text("### ✦ EXPLORE CATEGORIES"),
                json!({"type":1,"components":[{
                    "type":3,"custom_id":"moon:category","placeholder":"Select a command category...",
                    "min_values":1,"max_values":1,
                    "options":[
                        {"label":"🎵 Music & Playback","value":"music","description":"Music playback commands"},
                        {"label":"📜 Queue Management","value":"queue","description":"Manage your queue"},
                        {"label":"🎚️ Audio Filters","value":"filter","description":"Customize audio"},
                        {"label":"🔊 Volume Controls","value":"volume","description":"Control volume"},
                        {"label":"💿 Playlists","value":"playlist","description":"Manage playlists"},
                        {"label":"📻 Radio","value":"radio","description":"Radio features"},
                        {"label":"🛠️ Utilities","value":"utility","description":"Useful commands"},
                        {"label":"⚙️ Settings","value":"settings","description":"Configure MOON"},
                        {"label":"💎 Premium","value":"premium","description":"Premium features"},
                        {"label":"🌙 Information","value":"info","description":"Bot information"}
                    ]
                }]}),
                separator(),
                json!({"type":1,"components":[
                    {"type":2,"style":2,"label":"Home","custom_id":"moon:home"},
                    {"type":2,"style":2,"label":"Commands","custom_id":"moon:commands"}
                ]}),
                text("-# ✦ POWERED BY MOON • MADE WITH ♡")
            ]
        })]
    }

    pub fn category_components(category: &str) -> Vec<Value> {
        let (title, commands) = match category {
            "music" => ("🎵 Music & Playback", vec!["play","pause","resume","skip","stop"]),
            "queue" => ("📜 Queue Management", vec!["queue","clear","shuffle","remove"]),
            "filter" => ("🎚️ Audio Filters", vec!["bassboost","nightcore","8d","vaporwave"]),
            "volume" => ("🔊 Volume Controls", vec!["volume","volup","voldown"]),
            "playlist" => ("💿 Playlists", vec!["playlist","save","load"]),
            "radio" => ("📻 Radio", vec!["radio","stations"]),
            "utility" => ("🛠️ Utilities", vec!["help","ping","uptime"]),
            "settings" => ("⚙️ Settings", vec!["settings","prefix"]),
            "premium" => ("💎 Premium", vec!["premium","benefits"]),
            "info" => ("🌙 Information", vec!["about","stats","invite"]),
            _ => ("Commands", vec!["help"]),
        };
        let listing = commands.iter().map(|c| format!("`/{c}`")).collect::<Vec<_>>().join(" • ");
        vec![json!({"type":17,"accent_color":0x9B6BDB,"components":[
            text("# 🌙 MOON"), separator(),
            text(&format!("## {title}\n\n{listing}")),
            separator(),
            json!({"type":1,"components":[{"type":2,"style":2,"label":"← Back to Home","custom_id":"moon:home"}]}),
            text("-# MOON • COMMAND DIRECTORY")
        ]})]
    }
    fn text(s: &str) -> Value { json!({"type":10,"content":s}) }
    fn separator() -> Value { json!({"type":14,"divider":true,"spacing":1}) }
}
pub use layout::{home_components, category_components};

// Reserved for a future raw V2 interaction callback implementation.
pub async fn respond_v2() {}
