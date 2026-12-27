// which sound output is tried next: the default one, the default once more, then each other output. An output that is
// not the default may be one nobody hears, so a single failure of the default does not move away from it
pub struct OutputOrder;

impl OutputOrder {
    // the first output that opens, with whether it is the default one, and the reason of each try that failed.
    // `default` is asked before each try of the default output; `others` only when both tries have failed
    pub fn first_that_opens<D, T>(
        mut default: impl FnMut() -> Result<D, String>,
        others: impl FnOnce() -> Result<Vec<D>, String>,
        mut open: impl FnMut(D) -> Result<T, String>,
    ) -> (Option<(T, bool)>, Vec<String>) {
        let mut failures = Vec::new();
        for name in ["default output", "default output again"] {
            match default().and_then(&mut open) {
                Ok(opened) => return (Some((opened, true)), failures),
                Err(reason) => failures.push(format!("{name}: {reason}")),
            }
        }
        match others() {
            Ok(devices) => {
                for (index, device) in devices.into_iter().enumerate() {
                    match open(device) {
                        Ok(opened) => return (Some((opened, false)), failures),
                        Err(reason) => failures.push(format!("other output {}: {reason}", index + 1)),
                    }
                }
            }
            Err(reason) => failures.push(format!("other outputs: {reason}")),
        }
        (None, failures)
    }
}
