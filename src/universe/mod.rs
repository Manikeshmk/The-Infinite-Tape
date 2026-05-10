use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

pub struct Universe {
    seed: u64,
    camera_x: i32,
    camera_y: i32,
    zoom: f32,
    rng: StdRng,
    chunks: Vec<u64>,
    paused: bool,
    frame: u32,
}

impl Universe {
    pub fn new(seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);

        Universe {
            seed,
            camera_x: 0,
            camera_y: 0,
            zoom: 1.0,
            rng,
            chunks: Vec::with_capacity(2048),
            paused: false,
            frame: 0,
        }
    }

    pub fn generate_viewport(&mut self, width: usize, height: usize) -> Vec<u64> {
        let mut viewport = Vec::new();

        for y in 0..height {
            let mut line = 0u64;
            for x in 0..8 {
                let val = self.generate_cell(
                    self.camera_x + (x as i32) * (self.zoom as i32),
                    self.camera_y + (y as i32) * (self.zoom as i32),
                    self.frame,
                );
                line |= (val as u64) << (x * 8);
            }
            viewport.push(line);
        }

        viewport
    }

    fn generate_cell(&mut self, x: i32, y: i32, frame: u32) -> u8 {
        // Use deterministic generation based on position and seed
        let hash = self.hash_position(x, y, frame);

        // Starlayer - sparse stars
        if (hash & 0xFF) < 8 {
            return b'*';
        }

        // Galaxy markers
        if (hash >> 8) & 0xFF < 2 && ((x * x + y * y) % 100) < 10 {
            return b'@';
        }

        // Noise-based terrain
        let perlin_like = self.pseudo_perlin(x, y);
        if perlin_like < 0.3 {
            return b'#';
        }

        if perlin_like < 0.5 {
            return b'+';
        }

        if perlin_like < 0.7 {
            return b'.';
        }

        if perlin_like < 0.8 {
            return b'^';
        }

        // Animation
        if frame % 4 == 0 && (hash >> 16) & 0xFF < 16 {
            return b'~';
        }

        b' '
    }

    fn hash_position(&self, x: i32, y: i32, frame: u32) -> u32 {
        let mut hash = self.seed as u32;
        hash = hash.wrapping_mul(73856093);
        hash ^= (x as u32).wrapping_mul(19349663);
        hash = hash.wrapping_mul(83492791);
        hash ^= (y as u32).wrapping_mul(83492791);
        hash = hash.wrapping_mul(73856093);
        hash ^= frame.wrapping_mul(19349663);
        hash
    }

    fn pseudo_perlin(&self, x: i32, y: i32) -> f32 {
        let grid_x = x / 16;
        let grid_y = y / 16;

        let local_x = ((x % 16) as f32) / 16.0;
        let local_y = ((y % 16) as f32) / 16.0;

        let n00 = self.noise(grid_x, grid_y);
        let n10 = self.noise(grid_x + 1, grid_y);
        let n01 = self.noise(grid_x, grid_y + 1);
        let n11 = self.noise(grid_x + 1, grid_y + 1);

        let u = self.smoothstep(local_x);
        let v = self.smoothstep(local_y);

        let nx0 = self.lerp(n00, n10, u);
        let nx1 = self.lerp(n01, n11, u);
        self.lerp(nx0, nx1, v)
    }

    fn noise(&self, x: i32, y: i32) -> f32 {
        let hash = self.hash_position(x, y, 0) as f32;
        ((hash * 43758.5453).sin() * 0.5) + 0.5
    }

    fn smoothstep(&self, t: f32) -> f32 {
        t * t * (3.0 - 2.0 * t)
    }

    fn lerp(&self, a: f32, b: f32, t: f32) -> f32 {
        a * (1.0 - t) + b * t
    }

    pub fn update(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.paused {
            self.frame += 1;
        }
        Ok(())
    }

    pub fn handle_input(&mut self, key: char) -> Result<bool, Box<dyn std::error::Error>> {
        match key {
            'W' | 'w' => self.camera_y -= 1,
            'A' | 'a' => self.camera_x -= 1,
            'S' | 's' => self.camera_y += 1,
            'D' | 'd' => self.camera_x += 1,
            'Q' | 'q' => self.zoom *= 0.9,
            'E' | 'e' => self.zoom *= 1.1,
            ' ' => self.paused = !self.paused,
            'R' | 'r' => {
                self.camera_x = 0;
                self.camera_y = 0;
                self.zoom = 1.0;
                self.frame = 0;
            }
            '\x1b' => return Ok(false),
            _ => {}
        }
        Ok(true)
    }

    pub fn get_viewport(&mut self) -> Vec<u64> {
        self.generate_viewport(80, 20)
    }

    pub fn camera_x(&self) -> i32 {
        self.camera_x
    }

    pub fn camera_y(&self) -> i32 {
        self.camera_y
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }
}
