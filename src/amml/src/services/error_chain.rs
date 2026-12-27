use std::error::Error;

// writes an error with its causes, which `Display` alone can leave out
pub struct ErrorChain;

impl ErrorChain {
    // the message of the error and of each `source()`, joined with `: `
    pub fn text(error: &dyn Error) -> String {
        let mut text = error.to_string();
        let mut source = error.source();
        while let Some(cause) = source {
            text.push_str(": ");
            text.push_str(&cause.to_string());
            source = cause.source();
        }
        text
    }
}
