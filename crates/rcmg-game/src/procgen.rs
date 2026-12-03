//! Procedural generation utilities
//!
//! Provides noise functions and sampling algorithms for procedural content generation.

extern crate alloc;
use alloc::vec::Vec;

/// Perlin noise generator
///
/// Classic gradient noise algorithm for smooth, natural-looking patterns.
#[derive(Debug, Clone)]
pub struct PerlinNoise {
    /// Permutation table for pseudo-random gradients
    perm: [u8; 512],
}

impl PerlinNoise {
    /// Create a new Perlin noise generator with a seed
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PerlinNoise;
    ///
    /// let noise = PerlinNoise::new(42);
    /// let value = noise.noise2d(0.5, 0.5);
    /// assert!(value >= -1.0 && value <= 1.0);
    /// ```
    pub fn new(seed: u32) -> Self {
        let mut perm = [0u8; 512];

        // Initialize permutation table with seed
        for (i, item) in perm.iter_mut().enumerate().take(256) {
            *item = i as u8;
        }

        // Shuffle using simple LCG
        let mut rng = seed;
        for i in (1..256).rev() {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let j = (rng % (i as u32 + 1)) as usize;
            perm.swap(i, j);
        }

        // Duplicate for wrapping
        for i in 0..256 {
            perm[i + 256] = perm[i];
        }

        Self { perm }
    }

    /// Generate 2D Perlin noise
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate
    /// * `y` - Y coordinate
    ///
    /// # Returns
    ///
    /// Noise value in range [-1, 1]
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PerlinNoise;
    ///
    /// let noise = PerlinNoise::new(0);
    /// let value = noise.noise2d(1.5, 2.3);
    /// assert!(value >= -1.0 && value <= 1.0);
    /// ```
    pub fn noise2d(&self, x: f32, y: f32) -> f32 {
        // Find unit grid cell containing point
        let xi = (x.floor() as i32 & 255) as usize;
        let yi = (y.floor() as i32 & 255) as usize;

        // Relative position within cell
        let xf = x - x.floor();
        let yf = y - y.floor();

        // Fade curves
        let u = fade(xf);
        let v = fade(yf);

        // Hash coordinates of 4 corners
        let aa = self.perm[self.perm[xi] as usize + yi] as usize;
        let ab = self.perm[self.perm[xi] as usize + yi + 1] as usize;
        let ba = self.perm[self.perm[xi + 1] as usize + yi] as usize;
        let bb = self.perm[self.perm[xi + 1] as usize + yi + 1] as usize;

        // Blend results from 4 corners
        let x1 = lerp(
            grad2d(self.perm[aa], xf, yf),
            grad2d(self.perm[ba], xf - 1.0, yf),
            u,
        );
        let x2 = lerp(
            grad2d(self.perm[ab], xf, yf - 1.0),
            grad2d(self.perm[bb], xf - 1.0, yf - 1.0),
            u,
        );

        lerp(x1, x2, v)
    }

    /// Generate 3D Perlin noise
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PerlinNoise;
    ///
    /// let noise = PerlinNoise::new(0);
    /// let value = noise.noise3d(1.5, 2.3, 0.7);
    /// assert!(value >= -1.0 && value <= 1.0);
    /// ```
    pub fn noise3d(&self, x: f32, y: f32, z: f32) -> f32 {
        // Find unit cube containing point
        let xi = (x.floor() as i32 & 255) as usize;
        let yi = (y.floor() as i32 & 255) as usize;
        let zi = (z.floor() as i32 & 255) as usize;

        // Relative position within cube
        let xf = x - x.floor();
        let yf = y - y.floor();
        let zf = z - z.floor();

        // Fade curves
        let u = fade(xf);
        let v = fade(yf);
        let w = fade(zf);

        // Hash coordinates of 8 corners
        let aaa = self.perm[self.perm[self.perm[xi] as usize + yi] as usize + zi] as usize;
        let aba = self.perm[self.perm[self.perm[xi] as usize + yi + 1] as usize + zi] as usize;
        let aab = self.perm[self.perm[self.perm[xi] as usize + yi] as usize + zi + 1] as usize;
        let abb = self.perm[self.perm[self.perm[xi] as usize + yi + 1] as usize + zi + 1] as usize;
        let baa = self.perm[self.perm[self.perm[xi + 1] as usize + yi] as usize + zi] as usize;
        let bba = self.perm[self.perm[self.perm[xi + 1] as usize + yi + 1] as usize + zi] as usize;
        let bab = self.perm[self.perm[self.perm[xi + 1] as usize + yi] as usize + zi + 1] as usize;
        let bbb =
            self.perm[self.perm[self.perm[xi + 1] as usize + yi + 1] as usize + zi + 1] as usize;

        // Blend results from 8 corners
        let x1 = lerp(
            grad3d(self.perm[aaa], xf, yf, zf),
            grad3d(self.perm[baa], xf - 1.0, yf, zf),
            u,
        );
        let x2 = lerp(
            grad3d(self.perm[aba], xf, yf - 1.0, zf),
            grad3d(self.perm[bba], xf - 1.0, yf - 1.0, zf),
            u,
        );
        let y1 = lerp(x1, x2, v);

        let x3 = lerp(
            grad3d(self.perm[aab], xf, yf, zf - 1.0),
            grad3d(self.perm[bab], xf - 1.0, yf, zf - 1.0),
            u,
        );
        let x4 = lerp(
            grad3d(self.perm[abb], xf, yf - 1.0, zf - 1.0),
            grad3d(self.perm[bbb], xf - 1.0, yf - 1.0, zf - 1.0),
            u,
        );
        let y2 = lerp(x3, x4, v);

        lerp(y1, y2, w)
    }

    /// Generate fractal Brownian motion (fBm) noise
    ///
    /// Combines multiple octaves of Perlin noise for more natural patterns.
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PerlinNoise;
    ///
    /// let noise = PerlinNoise::new(0);
    /// let value = noise.fbm2d(1.5, 2.3, 4, 2.0, 0.5);
    /// assert!(value >= -1.0 && value <= 1.0);
    /// ```
    pub fn fbm2d(&self, x: f32, y: f32, octaves: u32, lacunarity: f32, persistence: f32) -> f32 {
        let mut total = 0.0;
        let mut frequency = 1.0;
        let mut amplitude = 1.0;
        let mut max_value = 0.0;

        for _ in 0..octaves {
            total += self.noise2d(x * frequency, y * frequency) * amplitude;
            max_value += amplitude;
            amplitude *= persistence;
            frequency *= lacunarity;
        }

        total / max_value
    }

    /// Generate fractal Brownian motion (fBm) noise in 3D
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PerlinNoise;
    ///
    /// let noise = PerlinNoise::new(0);
    /// let value = noise.fbm3d(1.5, 2.3, 0.7, 4, 2.0, 0.5);
    /// assert!(value >= -1.0 && value <= 1.0);
    /// ```
    pub fn fbm3d(
        &self,
        x: f32,
        y: f32,
        z: f32,
        octaves: u32,
        lacunarity: f32,
        persistence: f32,
    ) -> f32 {
        let mut total = 0.0;
        let mut frequency = 1.0;
        let mut amplitude = 1.0;
        let mut max_value = 0.0;

        for _ in 0..octaves {
            total += self.noise3d(x * frequency, y * frequency, z * frequency) * amplitude;
            max_value += amplitude;
            amplitude *= persistence;
            frequency *= lacunarity;
        }

        total / max_value
    }
}

/// Fade function for smooth interpolation (6t^5 - 15t^4 + 10t^3)
#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Linear interpolation
#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + t * (b - a)
}

/// 2D gradient function
#[inline]
fn grad2d(hash: u8, x: f32, y: f32) -> f32 {
    let h = hash & 3;
    let u = if h < 2 { x } else { y };
    let v = if h < 2 { y } else { x };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// 3D gradient function
#[inline]
fn grad3d(hash: u8, x: f32, y: f32, z: f32) -> f32 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 {
        y
    } else if h == 12 || h == 14 {
        x
    } else {
        z
    };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// Poisson disk sampling for evenly distributed points
///
/// Generates points with minimum distance constraint using Bridson's algorithm.
#[derive(Debug, Clone)]
pub struct PoissonDiskSampler {
    /// Minimum distance between points
    min_distance: f32,
    /// Random seed
    seed: u32,
}

impl PoissonDiskSampler {
    /// Create a new Poisson disk sampler
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PoissonDiskSampler;
    ///
    /// let sampler = PoissonDiskSampler::new(1.0, 42);
    /// ```
    pub fn new(min_distance: f32, seed: u32) -> Self {
        Self { min_distance, seed }
    }

    /// Generate samples in a 2D rectangle
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PoissonDiskSampler;
    ///
    /// let sampler = PoissonDiskSampler::new(2.0, 42);
    /// let points = sampler.sample_2d(10.0, 10.0, 30);
    /// assert!(points.len() > 0);
    /// ```
    pub fn sample_2d(&self, width: f32, height: f32, max_attempts: u32) -> Vec<(f32, f32)> {
        let cell_size = self.min_distance / 2.0_f32.sqrt();
        let grid_width = (width / cell_size).ceil() as usize + 1;
        let grid_height = (height / cell_size).ceil() as usize + 1;

        let mut grid = vec![None; grid_width * grid_height];
        let mut active_list = Vec::new();
        let mut points = Vec::new();

        let mut rng = self.seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        let initial_x = rand() * width;
        let initial_y = rand() * height;
        let initial_point = (initial_x, initial_y);

        points.push(initial_point);
        active_list.push(initial_point);

        let grid_x = (initial_x / cell_size) as usize;
        let grid_y = (initial_y / cell_size) as usize;
        grid[grid_y * grid_width + grid_x] = Some(points.len() - 1);

        while !active_list.is_empty() {
            let idx = (rand() * active_list.len() as f32) as usize;
            let point = active_list[idx];
            let mut found = false;

            for _ in 0..max_attempts {
                let angle = rand() * 2.0 * core::f32::consts::PI;
                let radius = self.min_distance * (1.0 + rand());
                let new_x = point.0 + radius * angle.cos();
                let new_y = point.1 + radius * angle.sin();

                if new_x < 0.0 || new_x >= width || new_y < 0.0 || new_y >= height {
                    continue;
                }

                let grid_x = (new_x / cell_size) as usize;
                let grid_y = (new_y / cell_size) as usize;
                let mut valid = true;

                let x_start = grid_x.saturating_sub(2);
                let x_end = (grid_x + 3).min(grid_width);
                let y_start = grid_y.saturating_sub(2);
                let y_end = (grid_y + 3).min(grid_height);

                'outer: for gy in y_start..y_end {
                    for gx in x_start..x_end {
                        if let Some(neighbor_idx) = grid[gy * grid_width + gx] {
                            let neighbor = points[neighbor_idx];
                            let dx = new_x - neighbor.0;
                            let dy = new_y - neighbor.1;
                            let dist_sq = dx * dx + dy * dy;

                            if dist_sq < self.min_distance * self.min_distance {
                                valid = false;
                                break 'outer;
                            }
                        }
                    }
                }

                if valid {
                    points.push((new_x, new_y));
                    active_list.push((new_x, new_y));
                    grid[grid_y * grid_width + grid_x] = Some(points.len() - 1);
                    found = true;
                    break;
                }
            }

            if !found {
                active_list.swap_remove(idx);
            }
        }

        points
    }

    /// Generate samples in a 3D box
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::PoissonDiskSampler;
    ///
    /// let sampler = PoissonDiskSampler::new(2.0, 42);
    /// let points = sampler.sample_3d(10.0, 10.0, 10.0, 30);
    /// assert!(points.len() > 0);
    /// ```
    pub fn sample_3d(
        &self,
        width: f32,
        height: f32,
        depth: f32,
        max_attempts: u32,
    ) -> Vec<(f32, f32, f32)> {
        let cell_size = self.min_distance / 3.0_f32.sqrt();
        let grid_width = (width / cell_size).ceil() as usize + 1;
        let grid_height = (height / cell_size).ceil() as usize + 1;
        let grid_depth = (depth / cell_size).ceil() as usize + 1;

        let grid_size = grid_width * grid_height * grid_depth;
        let mut grid = vec![None; grid_size];
        let mut active_list = Vec::new();
        let mut points = Vec::new();

        let mut rng = self.seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        let initial_x = rand() * width;
        let initial_y = rand() * height;
        let initial_z = rand() * depth;
        let initial_point = (initial_x, initial_y, initial_z);

        points.push(initial_point);
        active_list.push(initial_point);

        let grid_x = (initial_x / cell_size) as usize;
        let grid_y = (initial_y / cell_size) as usize;
        let grid_z = (initial_z / cell_size) as usize;
        grid[(grid_z * grid_height + grid_y) * grid_width + grid_x] = Some(points.len() - 1);

        while !active_list.is_empty() {
            let idx = (rand() * active_list.len() as f32) as usize;
            let point = active_list[idx];
            let mut found = false;

            for _ in 0..max_attempts {
                let theta = rand() * 2.0 * core::f32::consts::PI;
                let phi = rand() * core::f32::consts::PI;
                let radius = self.min_distance * (1.0 + rand());

                let new_x = point.0 + radius * phi.sin() * theta.cos();
                let new_y = point.1 + radius * phi.sin() * theta.sin();
                let new_z = point.2 + radius * phi.cos();

                if new_x < 0.0
                    || new_x >= width
                    || new_y < 0.0
                    || new_y >= height
                    || new_z < 0.0
                    || new_z >= depth
                {
                    continue;
                }

                let grid_x = (new_x / cell_size) as usize;
                let grid_y = (new_y / cell_size) as usize;
                let grid_z = (new_z / cell_size) as usize;
                let mut valid = true;

                let x_start = grid_x.saturating_sub(2);
                let x_end = (grid_x + 3).min(grid_width);
                let y_start = grid_y.saturating_sub(2);
                let y_end = (grid_y + 3).min(grid_height);
                let z_start = grid_z.saturating_sub(2);
                let z_end = (grid_z + 3).min(grid_depth);

                'outer: for gz in z_start..z_end {
                    for gy in y_start..y_end {
                        for gx in x_start..x_end {
                            if let Some(neighbor_idx) =
                                grid[(gz * grid_height + gy) * grid_width + gx]
                            {
                                let neighbor = points[neighbor_idx];
                                let dx = new_x - neighbor.0;
                                let dy = new_y - neighbor.1;
                                let dz = new_z - neighbor.2;
                                let dist_sq = dx * dx + dy * dy + dz * dz;

                                if dist_sq < self.min_distance * self.min_distance {
                                    valid = false;
                                    break 'outer;
                                }
                            }
                        }
                    }
                }

                if valid {
                    points.push((new_x, new_y, new_z));
                    active_list.push((new_x, new_y, new_z));
                    grid[(grid_z * grid_height + grid_y) * grid_width + grid_x] =
                        Some(points.len() - 1);
                    found = true;
                    break;
                }
            }

            if !found {
                active_list.swap_remove(idx);
            }
        }

        points
    }
}

/// L-System (Lindenmayer System) for procedural generation
///
/// A formal grammar system for modeling plant growth and fractal patterns.
#[derive(Debug, Clone)]
pub struct LSystem {
    /// Production rules mapping symbols to replacement strings
    rules: Vec<(char, Vec<char>)>,
}

impl Default for LSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl LSystem {
    /// Create a new L-System with production rules
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::LSystem;
    ///
    /// let mut lsystem = LSystem::new();
    /// lsystem.add_rule('F', "FF");
    /// lsystem.add_rule('X', "F+[[X]-X]-F[-FX]+X");
    /// ```
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Add a production rule
    ///
    /// # Arguments
    ///
    /// * `symbol` - The symbol to replace
    /// * `replacement` - The replacement string
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::LSystem;
    ///
    /// let mut lsystem = LSystem::new();
    /// lsystem.add_rule('A', "AB");
    /// lsystem.add_rule('B', "A");
    /// ```
    pub fn add_rule(&mut self, symbol: char, replacement: &str) {
        self.rules.push((symbol, replacement.chars().collect()));
    }

    /// Generate string after n iterations
    ///
    /// # Arguments
    ///
    /// * `axiom` - Starting string
    /// * `iterations` - Number of iterations to apply rules
    ///
    /// # Returns
    ///
    /// Generated string after applying production rules
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::LSystem;
    ///
    /// let mut lsystem = LSystem::new();
    /// lsystem.add_rule('A', "AB");
    /// lsystem.add_rule('B', "A");
    ///
    /// let result = lsystem.generate("A", 3);
    /// assert_eq!(result, vec!['A', 'B', 'A', 'A', 'B']);
    /// ```
    pub fn generate(&self, axiom: &str, iterations: u32) -> Vec<char> {
        let mut current: Vec<char> = axiom.chars().collect();

        for _ in 0..iterations {
            let mut next = Vec::new();

            for &symbol in &current {
                let mut found = false;

                for (rule_symbol, replacement) in &self.rules {
                    if symbol == *rule_symbol {
                        next.extend_from_slice(replacement);
                        found = true;
                        break;
                    }
                }

                if !found {
                    next.push(symbol);
                }
            }

            current = next;
        }

        current
    }

    /// Generate string with length limit
    ///
    /// Stops generation if the string exceeds max_length.
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::LSystem;
    ///
    /// let mut lsystem = LSystem::new();
    /// lsystem.add_rule('F', "FF");
    ///
    /// let result = lsystem.generate_limited("F", 10, 100);
    /// assert!(result.len() <= 100);
    /// ```
    pub fn generate_limited(&self, axiom: &str, iterations: u32, max_length: usize) -> Vec<char> {
        let mut current: Vec<char> = axiom.chars().collect();

        for _ in 0..iterations {
            if current.len() >= max_length {
                break;
            }

            let mut next = Vec::new();

            for &symbol in &current {
                if next.len() >= max_length {
                    break;
                }

                let mut found = false;

                for (rule_symbol, replacement) in &self.rules {
                    if symbol == *rule_symbol {
                        next.extend_from_slice(replacement);
                        found = true;
                        break;
                    }
                }

                if !found {
                    next.push(symbol);
                }
            }

            current = next;
        }

        if current.len() > max_length {
            current.truncate(max_length);
        }

        current
    }

    /// Interpret L-System string as turtle graphics commands
    ///
    /// Returns a list of line segments for rendering.
    ///
    /// # Turtle Commands
    ///
    /// - `F`: Move forward and draw
    /// - `f`: Move forward without drawing
    /// - `+`: Turn right by angle
    /// - `-`: Turn left by angle
    /// - `[`: Push state (position and angle)
    /// - `]`: Pop state
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_game::procgen::LSystem;
    ///
    /// let mut lsystem = LSystem::new();
    /// lsystem.add_rule('F', "F+F-F-F+F");
    ///
    /// let result = lsystem.generate("F", 2);
    /// let lines = lsystem.interpret_turtle(&result, 90.0, 1.0);
    /// assert!(lines.len() > 0);
    /// ```
    pub fn interpret_turtle(
        &self,
        commands: &[char],
        angle_deg: f32,
        step_size: f32,
    ) -> Vec<((f32, f32), (f32, f32))> {
        let mut lines = Vec::new();
        let mut x = 0.0_f32;
        let mut y = 0.0_f32;
        let mut angle = 90.0_f32; // Start pointing up
        let mut stack = Vec::new();

        for &cmd in commands {
            match cmd {
                'F' | 'G' => {
                    // Move forward and draw
                    let new_x = x + step_size * angle.to_radians().cos();
                    let new_y = y + step_size * angle.to_radians().sin();
                    lines.push(((x, y), (new_x, new_y)));
                    x = new_x;
                    y = new_y;
                }
                'f' => {
                    // Move forward without drawing
                    x += step_size * angle.to_radians().cos();
                    y += step_size * angle.to_radians().sin();
                }
                '+' => {
                    // Turn right
                    angle -= angle_deg;
                }
                '-' => {
                    // Turn left
                    angle += angle_deg;
                }
                '[' => {
                    // Push state
                    stack.push((x, y, angle));
                }
                ']' => {
                    // Pop state
                    if let Some((saved_x, saved_y, saved_angle)) = stack.pop() {
                        x = saved_x;
                        y = saved_y;
                        angle = saved_angle;
                    }
                }
                _ => {
                    // Ignore unknown commands
                }
            }
        }

        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perlin_noise_creation() {
        let noise = PerlinNoise::new(42);
        assert_eq!(noise.perm.len(), 512);
    }

    #[test]
    fn test_noise2d_range() {
        let noise = PerlinNoise::new(0);

        for i in 0..100 {
            let x = i as f32 * 0.1;
            let y = i as f32 * 0.1;
            let value = noise.noise2d(x, y);
            assert!(
                (-1.0..=1.0).contains(&value),
                "Value {} out of range",
                value
            );
        }
    }

    #[test]
    fn test_noise3d_range() {
        let noise = PerlinNoise::new(0);

        for i in 0..100 {
            let x = i as f32 * 0.1;
            let y = i as f32 * 0.1;
            let z = i as f32 * 0.1;
            let value = noise.noise3d(x, y, z);
            assert!(
                (-1.0..=1.0).contains(&value),
                "Value {} out of range",
                value
            );
        }
    }

    #[test]
    fn test_noise_deterministic() {
        let noise1 = PerlinNoise::new(42);
        let noise2 = PerlinNoise::new(42);

        assert_eq!(noise1.noise2d(1.5, 2.3), noise2.noise2d(1.5, 2.3));
        assert_eq!(noise1.noise3d(1.5, 2.3, 0.7), noise2.noise3d(1.5, 2.3, 0.7));
    }

    #[test]
    fn test_noise_different_seeds() {
        let noise1 = PerlinNoise::new(42);
        let noise2 = PerlinNoise::new(43);

        assert_ne!(noise1.noise2d(1.5, 2.3), noise2.noise2d(1.5, 2.3));
    }

    #[test]
    fn test_fbm2d_range() {
        let noise = PerlinNoise::new(0);

        for i in 0..50 {
            let x = i as f32 * 0.1;
            let y = i as f32 * 0.1;
            let value = noise.fbm2d(x, y, 4, 2.0, 0.5);
            assert!(
                (-1.0..=1.0).contains(&value),
                "fBm value {} out of range",
                value
            );
        }
    }

    #[test]
    fn test_fbm3d_range() {
        let noise = PerlinNoise::new(0);

        for i in 0..50 {
            let x = i as f32 * 0.1;
            let y = i as f32 * 0.1;
            let z = i as f32 * 0.1;
            let value = noise.fbm3d(x, y, z, 4, 2.0, 0.5);
            assert!(
                (-1.0..=1.0).contains(&value),
                "fBm value {} out of range",
                value
            );
        }
    }

    #[test]
    fn test_noise_continuity() {
        let noise = PerlinNoise::new(0);

        // Test that nearby points have similar values
        let v1 = noise.noise2d(1.0, 1.0);
        let v2 = noise.noise2d(1.01, 1.0);

        assert!((v1 - v2).abs() < 0.1, "Noise not continuous");
    }

    #[test]
    fn test_poisson_disk_sampler_creation() {
        let sampler = PoissonDiskSampler::new(1.0, 42);
        assert_eq!(sampler.min_distance, 1.0);
    }

    #[test]
    fn test_poisson_disk_2d_generates_points() {
        let sampler = PoissonDiskSampler::new(2.0, 42);
        let points = sampler.sample_2d(20.0, 20.0, 30);

        assert!(!points.is_empty());
        assert!(points.len() < 200);
    }

    #[test]
    fn test_poisson_disk_2d_min_distance() {
        let sampler = PoissonDiskSampler::new(2.0, 42);
        let points = sampler.sample_2d(20.0, 20.0, 30);

        for i in 0..points.len() {
            for j in (i + 1)..points.len() {
                let dx = points[i].0 - points[j].0;
                let dy = points[i].1 - points[j].1;
                let dist = (dx * dx + dy * dy).sqrt();
                assert!(dist >= 1.9);
            }
        }
    }

    #[test]
    fn test_poisson_disk_2d_bounds() {
        let sampler = PoissonDiskSampler::new(2.0, 42);
        let points = sampler.sample_2d(20.0, 20.0, 30);

        for point in &points {
            assert!(point.0 >= 0.0 && point.0 < 20.0);
            assert!(point.1 >= 0.0 && point.1 < 20.0);
        }
    }

    #[test]
    fn test_poisson_disk_3d_generates_points() {
        let sampler = PoissonDiskSampler::new(3.0, 42);
        let points = sampler.sample_3d(20.0, 20.0, 20.0, 30);

        assert!(!points.is_empty());
    }

    #[test]
    fn test_poisson_disk_deterministic() {
        let sampler1 = PoissonDiskSampler::new(2.0, 42);
        let sampler2 = PoissonDiskSampler::new(2.0, 42);

        let points1 = sampler1.sample_2d(20.0, 20.0, 30);
        let points2 = sampler2.sample_2d(20.0, 20.0, 30);

        assert_eq!(points1.len(), points2.len());
        for i in 0..points1.len() {
            assert_eq!(points1[i], points2[i]);
        }
    }

    #[test]
    fn test_lsystem_creation() {
        let lsystem = LSystem::new();
        assert_eq!(lsystem.rules.len(), 0);
    }

    #[test]
    fn test_lsystem_add_rule() {
        let mut lsystem = LSystem::new();
        lsystem.add_rule('A', "AB");
        lsystem.add_rule('B', "A");
        assert_eq!(lsystem.rules.len(), 2);
    }

    #[test]
    fn test_lsystem_algae() {
        let mut lsystem = LSystem::new();
        lsystem.add_rule('A', "AB");
        lsystem.add_rule('B', "A");

        let result = lsystem.generate("A", 0);
        assert_eq!(result.iter().collect::<String>(), "A");

        let result = lsystem.generate("A", 1);
        assert_eq!(result.iter().collect::<String>(), "AB");

        let result = lsystem.generate("A", 2);
        assert_eq!(result.iter().collect::<String>(), "ABA");

        let result = lsystem.generate("A", 3);
        assert_eq!(result.iter().collect::<String>(), "ABAAB");
    }

    #[test]
    fn test_lsystem_koch_curve() {
        let mut lsystem = LSystem::new();
        lsystem.add_rule('F', "F+F-F-F+F");

        let result = lsystem.generate("F", 1);
        assert_eq!(result.iter().collect::<String>(), "F+F-F-F+F");

        let result = lsystem.generate("F", 2);
        assert!(result.len() > 20);
    }

    #[test]
    fn test_lsystem_no_rule() {
        let lsystem = LSystem::new();
        let result = lsystem.generate("ABC", 3);
        assert_eq!(result.iter().collect::<String>(), "ABC");
    }

    #[test]
    fn test_lsystem_generate_limited() {
        let mut lsystem = LSystem::new();
        lsystem.add_rule('F', "FF");

        let result = lsystem.generate_limited("F", 10, 100);
        assert!(result.len() <= 100);
    }

    #[test]
    fn test_lsystem_turtle_forward() {
        let lsystem = LSystem::new();
        let commands = vec!['F', 'F', 'F'];
        let lines = lsystem.interpret_turtle(&commands, 90.0, 1.0);

        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn test_lsystem_turtle_turn() {
        let lsystem = LSystem::new();
        let commands = vec!['F', '+', 'F'];
        let lines = lsystem.interpret_turtle(&commands, 90.0, 1.0);

        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn test_lsystem_turtle_stack() {
        let lsystem = LSystem::new();
        let commands = vec!['F', '[', '+', 'F', ']', '-', 'F'];
        let lines = lsystem.interpret_turtle(&commands, 90.0, 1.0);

        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn test_lsystem_plant() {
        let mut lsystem = LSystem::new();
        lsystem.add_rule('X', "F+[[X]-X]-F[-FX]+X");
        lsystem.add_rule('F', "FF");

        let result = lsystem.generate("X", 2);
        assert!(result.len() > 10);

        let lines = lsystem.interpret_turtle(&result, 25.0, 1.0);
        assert!(!lines.is_empty());
    }
}
