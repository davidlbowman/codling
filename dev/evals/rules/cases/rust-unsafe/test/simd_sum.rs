// in home
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{__m128i, _mm_add_epi32, _mm_loadu_si128, _mm_setzero_si128, _mm_storeu_si128};

#[cfg(target_arch = "x86_64")]
pub fn sum(numbers: &[i32]) -> i32 {
    let (chunks, rest) = numbers.as_chunks::<4>();
    let mut lanes = [0i32; 4];
    // SAFETY: SSE2 is part of x86-64, and the unaligned variants accept any address.
    unsafe {
        let mut total = _mm_setzero_si128();
        for chunk in chunks {
            total = _mm_add_epi32(total, _mm_loadu_si128(chunk.as_ptr().cast::<__m128i>()));
        }
        _mm_storeu_si128(lanes.as_mut_ptr().cast::<__m128i>(), total);
    }
    lanes.iter().chain(rest).fold(0, |sum, number| sum.wrapping_add(*number))
}

#[cfg(not(target_arch = "x86_64"))]
pub fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |sum, number| sum.wrapping_add(*number))
}

pub fn average(numbers: &[i32]) -> Option<i32> {
    let count = i32::try_from(numbers.len()).ok().filter(|count| *count > 0)?;
    Some(sum(numbers) / count)
}
