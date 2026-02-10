#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = jaq_fmts::read::cbor::parse_many(data).try_for_each(|r| r.map(|_| ()));
});
