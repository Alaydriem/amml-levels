// how much the open sound output may play: the default one every sound, a replacement one sound, so that the next
// sound opens from the default again
#[derive(Default)]
pub struct OutputUse {
    replacement: bool,
    played: bool,
}

impl OutputUse {
    pub fn new(default_output: bool) -> Self {
        Self { replacement: !default_output, played: false }
    }

    // whether the output may play one more sound, which it then counts
    pub fn take(&mut self) -> bool {
        if self.replacement && self.played {
            return false;
        }
        self.played = true;
        true
    }
}
