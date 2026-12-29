use std::error::Error;
use std::fmt;

use alaydriem_levels::services::ErrorChain;

// an error with a message and, optionally, a cause
#[derive(Debug)]
struct ChainedError {
    message: &'static str,
    cause: Option<Box<ChainedError>>,
}

impl fmt::Display for ChainedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for ChainedError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause.as_deref().map(|cause| cause as &(dyn Error + 'static))
    }
}

#[test]
fn error_chain_names_every_cause() {
    let root = ChainedError { message: "access denied", cause: None };
    let middle = ChainedError { message: "stream not built", cause: Some(Box::new(root)) };
    let error = ChainedError { message: "output not opened", cause: Some(Box::new(middle)) };

    assert_eq!(ErrorChain::text(&error), "output not opened: stream not built: access denied");
}

#[test]
fn error_chain_of_an_error_without_a_cause_is_its_message() {
    let error = ChainedError { message: "no output device", cause: None };

    assert_eq!(ErrorChain::text(&error), "no output device");
}
