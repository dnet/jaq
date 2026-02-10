#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &str| {
    for _ in jaq_fmts::read::yaml::parse_many(data) {}
});
