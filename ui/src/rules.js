// Mirrors crates/engine/src/rules.rs. The engine clamps anyway; these only bound the inputs.
export const COUNT_MIN = 3
export const COUNT_MAX = 50
export const CLIP_MIN_S = 5
export const CLIP_MAX_S = 60
export const START_SEC_MIN = 0
export const START_SEC_MAX = 600

// Mirrors ROOM_CODE_LEN in src-tauri/src/config.rs.
export const ROOM_CODE_LEN = 6
export const THINK_MIN_S = 3
export const THINK_MAX_S = 120
