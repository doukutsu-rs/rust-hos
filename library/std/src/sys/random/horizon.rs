#[cfg(target_os = "horizon")]
use crate::sys::os::errno;

pub fn fill_bytes(v: &mut [u8]) {
    // TODO: move this out and use an abstraction for SVCs
    fn get_rand_u64() -> u64 {
        unsafe {
            static mut rand: u64 = 0x9E3779B97f4A7C15;
            rand ^= rand << 13;
            rand ^= rand >> 7;
            rand ^= rand << 17;
            rand
        }
    }

    // fill the buffer with random u64s
    for s in v.chunks_mut(8) {
        let rand = get_rand_u64();
        if s.len() == 8 {
            s.copy_from_slice(&rand.to_ne_bytes());
        } else {
            s.copy_from_slice(&rand.to_ne_bytes()[..s.len()]);
        }
    }
}