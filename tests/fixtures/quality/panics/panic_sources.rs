fn explodes() {
    panic!("boom");
}

fn never() -> ! {
    unreachable!("not possible");
}

fn missing(x: Option<i32>) -> i32 {
    x.expect("missing value")
}

#[cfg(never_enabled)]
compile_error!("required cfg missing");
