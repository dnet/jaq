#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &str| {
    let _ = jaq_fmts::read::xml::parse_many(data).try_for_each(|r| r.map(|_| ()));
});
