/// Deterministic mulberry32 PRNG matching the original TypeScript implementation.
#[derive(Debug, Clone)]
pub struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6D2B79F5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f64 / 4294967296.0) as f32
    }
}

/// Fast xorshift64 RNG for runtime effects and spawns.
#[derive(Debug, Clone)]
pub struct FastRng {
    state: u64,
}

impl FastRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / 16777216.0
    }

    pub fn range_f32(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }

    pub fn usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            0
        } else {
            (self.next_u64() as usize) % upper
        }
    }
}

pub fn hash2(a: i32, b: i32) -> f32 {
    let mut h = a.wrapping_mul(374761393).wrapping_add(b.wrapping_mul(668265263));
    h = (h ^ ((h as u32 >> 13) as i32)).wrapping_mul(1274126177);
    let u = (h ^ ((h as u32 >> 16) as i32)) as u32;
    (u as f64 / 4294967296.0) as f32
}
