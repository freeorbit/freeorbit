#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    dealphabet_degoogle_gmail::fuzz::archive(data);
});
