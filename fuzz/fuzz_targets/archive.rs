#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    freeorbit_uplink::fuzz::archive(data);
});
