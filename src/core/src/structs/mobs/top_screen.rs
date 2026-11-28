// the screen on top of the game's screen stack
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopScreen {
    Hud,
    Pause,
    Container,
    Start,
    Loading,
    Toast,
    Other,
}
