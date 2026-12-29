use std::cell::RefCell;

use levels_core::audio::OutputOrder;

#[test]
fn output_order_tries_the_default_twice_before_another_output() {
    let tried = RefCell::new(Vec::new());
    let mut lookups = 0;

    let (opened, failures) = OutputOrder::first_that_opens(
        // the default output is looked up for each try, so a changed default is seen
        || {
            lookups += 1;
            Ok(if lookups == 1 { "old default" } else { "new default" })
        },
        || Ok(vec!["monitor", "headset"]),
        |device| {
            tried.borrow_mut().push(device);
            if device == "headset" { Ok(device) } else { Err(format!("{device} refused")) }
        },
    );

    assert_eq!(*tried.borrow(), ["old default", "new default", "monitor", "headset"]);
    assert_eq!(opened, Some(("headset", false)));
    assert_eq!(
        failures,
        [
            "default output: old default refused",
            "default output again: new default refused",
            "other output 1: monitor refused",
        ]
    );
}

#[test]
fn output_order_keeps_the_default_that_opens_on_the_second_try() {
    let mut tries = 0;

    let (opened, failures) = OutputOrder::first_that_opens(
        || Ok("default"),
        || -> Result<Vec<&str>, String> { panic!("no other output is asked for") },
        |device| {
            tries += 1;
            if tries == 2 { Ok(device) } else { Err("busy".to_string()) }
        },
    );

    assert_eq!(opened, Some(("default", true)));
    assert_eq!(failures, ["default output: busy"]);
}

#[test]
fn output_order_names_every_reason_when_nothing_opens() {
    let (opened, failures) = OutputOrder::first_that_opens(
        || Err::<&str, _>("no output device".to_string()),
        || Err("the list failed".to_string()),
        Ok::<_, String>,
    );

    assert_eq!(opened, None);
    assert_eq!(
        failures,
        [
            "default output: no output device",
            "default output again: no output device",
            "other outputs: the list failed",
        ]
    );
}
