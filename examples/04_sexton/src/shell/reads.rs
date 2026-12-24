//! What the shell reads of a game's menu files. A game may make its own of
//! each of the template's screen files (`assets/ui/screens/`) and of its
//! theme: `just repo-check` holds such a file to its row here, and the
//! template's tests hold each row to the screen the shell opens.

/// For each screen file, the keys the shell's Rust looks up, a repeat's row
/// key as `<repeat>/<key>`. A key the shell's own mount can build is written
/// with it, `<key>|<mount>`: the file holds the one or the other. Last, what
/// the shell asks the theme for by name: its `sizes`, `text_styles` and
/// `looks`.
pub const READS: [(&str, &[&str]); 9] = [
    (
        "title",
        &[
            "continue",
            "new_game",
            "load",
            "settings",
            "quit",
            "back",
            "easy|difficulty_cards",
            "normal|difficulty_cards",
            "hard|difficulty_cards",
        ],
    ),
    (
        "settings",
        &[
            "display",
            "audio",
            "interface",
            "controls",
            "gameplay",
            "window_mode",
            "window_size",
            "vsync",
            "frame_rate_limit",
            "uncapped",
            "bloom",
            "brightness",
            "apply",
            "master",
            "music",
            "effects",
            "mute_unfocused",
            "ui_scale",
            "text_scale",
            "keybindings",
            "reset_bindings",
            "difficulty",
            "screen_shake",
            "damage_numbers",
            "pause_unfocused",
            "autosave",
            "reset_tab",
            "back",
        ],
    ),
    (
        "keybindings",
        &[
            "keys/primary",
            "keys/alternate",
            "keys/gamepad",
            "keys/reset",
            "reset_all",
            "back",
        ],
    ),
    (
        "saves",
        &[
            "autosaves/use",
            "autosaves/delete",
            "slots/use",
            "slots/delete",
            "back",
        ],
    ),
    (
        "pause",
        &[
            "resume",
            "save",
            "load",
            "settings",
            "quit_title",
            "quit_game",
        ],
    ),
    (
        "game_over",
        &["band", "card", "retry", "load", "quit_title"],
    ),
    ("sizes", &["pip"]),
    ("text_styles", &["heading"]),
    (
        "looks",
        &[
            "save_ready",
            "save_noted",
            "save_older",
            "save_newer",
            "save_damaged",
            "save_empty",
            "save_off",
            "delete",
            "delete_hot",
            "key_waiting",
        ],
    ),
];
