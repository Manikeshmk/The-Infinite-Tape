# Procedural Generation in The Infinite Tape

## Core Concepts

Procedural generation creates content algorithmically rather than manually. The Infinite Tape uses three primary techniques:

1. **Deterministic Hashing** - Seed-based coordinate transformation
2. **Pseudo-Perlin Noise** - Smooth gradients for natural terrain
3. **Cellular Automata** - Rule-based pattern generation

## Deterministic Hashing

### Purpose

Transform a world coordinate into a deterministic value that looks "random" but always produces the same result for the same input.

### Implementation

```rust
fn hash_position(&self, x: i32, y: i32, frame: u32) -> u32 {
    let mut hash = self.seed as u32;
    hash = hash.wrapping_mul(73856093);      // Magic number 1
    hash ^= (x as u32).wrapping_mul(19349663); // Magic number 2
    hash = hash.wrapping_mul(83492791);      // Magic number 3
    hash ^= (y as u32).wrapping_mul(83492791);
    hash = hash.wrapping_mul(73856093);
    hash ^= frame.wrapping_mul(19349663);    // Animation frame
    hash
}
```

### Why It Works

- **Magic Numbers** - Large primes with good bit distribution
- **Wrapping** - Handles overflow naturally
- **XOR** - Combines values without losing information
- **Frame Addition** - Creates animation over time

### Usage Example

```
Seed: 42
Position: (10, 20)
Frame: 5

→ Hash: 0x1A3F8C2E
→ Use for random value selection
→ Same input ALWAYS produces same hash
→ Different input usually produces different hash (collision rare)
```

## Pseudo-Perlin Noise

### Purpose

Create smooth, natural-looking terrain by interpolating noise values across a grid.

### Grid-Based Interpolation

```
     Grid points:           Local position:
     n00(10,5) ---- n10(11,5)
      |              |
      |  ✓(10.3,5.4) |      local_x = 0.3
      |              |      local_y = 0.4
     n01(10,6) ---- n11(11,6)
```

### Implementation

```rust
fn pseudo_perlin(&self, x: i32, y: i32) -> f32 {
    // 1. Get grid coordinates
    let grid_x = x / 16;        // 16x16 noise cells
    let grid_y = y / 16;

    // 2. Get local position within cell (0.0-1.0)
    let local_x = ((x % 16) as f32) / 16.0;
    let local_y = ((y % 16) as f32) / 16.0;

    // 3. Sample noise at 4 grid corners
    let n00 = self.noise(grid_x, grid_y);
    let n10 = self.noise(grid_x + 1, grid_y);
    let n01 = self.noise(grid_x, grid_y + 1);
    let n11 = self.noise(grid_x + 1, grid_y + 1);

    // 4. Smoothly interpolate
    let u = self.smoothstep(local_x);  // Smoothing curve
    let v = self.smoothstep(local_y);

    let nx0 = self.lerp(n00, n10, u);  // Linear interpolation
    let nx1 = self.lerp(n01, n11, u);
    self.lerp(nx0, nx1, v)             // Final smooth value
}
```

### Smoothstep Function

```rust
fn smoothstep(&self, t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
```

Creates smooth acceleration:

```
Linear:      Smoothstep:
1.0┌─────    1.0┌──╱
   │        /       │  ╱
0.5┤           0.5┤─╱
   │/             │╱
0.0└             0.0└
  0  0.5  1     0  0.5  1
```

### Terrain Mapping

The Perlin value (0.0-1.0) determines terrain type:

```rust
fn generate_cell(&self, x: i32, y: i32) -> u8 {
    let perlin = self.pseudo_perlin(x, y);

    if perlin < 0.3 {
        return b'#';      // Mountain
    }
    if perlin < 0.5 {
        return b'+';      // Slope
    }
    if perlin < 0.7 {
        return b'.';      // Plains
    }
    if perlin < 0.8 {
        return b'^';      // Hill
    }
    b' '                  // Valley/sky
}
```

### Visual Result

```
Noise value progression across space:
0.2   0.4   0.6   0.8
#     +     .     ^
#     +     .     ^
+     .     ^
```

Creates seamless terrain transitions!

## Cellular Automata (for Caves)

### Rule-Based Generation

Simple rules applied iteratively create complex structures:

```
1. Start with random cells (alive/dead)
2. Count neighbors (8 surrounding cells)
3. Apply rules:
   - Cell alive + ≥4 neighbors → Dies (overcrowding)
   - Cell alive + 2-3 neighbors → Survives
   - Cell dead + =3 neighbors → Born
4. Repeat N times
```

### Cave Generation Example

```rust
// Initial state: random
// Round 1: Apply rules → Some cells die/born
// Round 2: Apply rules → Patterns emerge
// Round 3+: Patterns stabilize into cave-like structures

Iteration 0:   Iteration 1:   Iteration 3:
█ █ █ █        ███ ███        ███████
█ █ █ █    →   █   █      →   █     █
█ █ █ █        ███ ███        ███████
```

### ASCII Application

```brainfuck
# Generate cellular automaton patterns
>++++++++[<++++++++++>-]<+++[>+++[
  >+++<-
]<-]
> [>.>.<.<-]
```

## Combining Techniques

### Multi-Layer Generation

```
Layer 1: Base terrain (Perlin noise)
Layer 2: Cave systems (Cellular automata)
Layer 3: Special features (Hashing)
Layer 4: Animation (Frame-based)
```

### Example Viewport Generation

```
Camera at (0, 0), seed=42

For each visible cell (x, y):
  1. Hash position: h = hash(x, y, frame)

  2. Check for rare features:
     if (h & 0xFF) < 8: return '*'    # Stars (0.3% chance)

  3. Apply Perlin terrain:
     perlin = pseudo_perlin(x, y)
     if perlin < 0.3: return '#'      # Mountain

  4. Animation:
     if frame % 4 == 0 && (h >> 16) < 16:
       return '~'                      # Twinkling effect

Output: Rendered viewport
```

## Seed-Based Exploration

### Deterministic Universe Property

```
Seed: 12345
└─→ Always generates same universe
└─→ Coordinates are absolute
└─→ Same (X,Y) always has same content
└─→ Can share coordinates: "Come see (500,200)"
```

### Infinite Uniqueness

```
Seed 1 → Universe A
Seed 2 → Universe B  (completely different!)
Seed 3 → Universe C
...
Seed N → Universe N

All unique, all infinite, all explorable
```

## Performance Considerations

### Viewport Caching Strategy

```
┌─────────────────┐
│ Generate Visible│
│  Cells (80×24)  │
└────────┬────────┘
         │
    ~1920 hash() calls per frame

Optimization: Hash only once per frame
              Reuse cached cells
```

### Coordinate Hashing Cost

- **Hash function**: ~20 CPU cycles
- **Calls per frame**: 1920
- **Total**: ~38K cycles (very fast)

### Memory vs Speed Tradeoff

```
Option A: Cache entire universe (impossible - infinite)
Option B: Cache viewport (2KB) ✓ Current approach
Option C: No cache, regenerate every frame (slower)
```

## Advanced Generation Techniques

### Fractal Patterns

```rust
// Use recursive hashing
fn fractal_hash(&self, x: i32, y: i32, depth: u32) -> f32 {
    let h = self.hash_position(x, y, 0);
    if depth == 0 {
        return (h & 0xFF) as f32 / 255.0;
    }
    let sub = self.fractal_hash(x * 2, y * 2, depth - 1);
    (h as f32 / 256.0 + sub / 2.0).min(1.0)
}
```

### Noise Combination

```rust
// Layer multiple noise functions
fn combined_noise(&self, x: i32, y: i32) -> f32 {
    let n1 = self.pseudo_perlin(x, y);
    let n2 = self.pseudo_perlin(x * 2, y * 2) * 0.5;
    let n3 = self.pseudo_perlin(x / 2, y / 2) * 0.25;
    (n1 + n2 + n3) / 1.75  // Normalize
}
```

### Biome Mapping

```rust
fn get_biome(&self, x: i32, y: i32) -> Biome {
    let temp = self.pseudo_perlin(x, y);
    let moisture = self.pseudo_perlin(x + 1000, y + 1000);

    match (temp, moisture) {
        (t, _) if t < 0.2 => Biome::Snow,
        (t, m) if t > 0.7 && m < 0.3 => Biome::Desert,
        (t, m) if m > 0.6 => Biome::Forest,
        _ => Biome::Plains,
    }
}
```

## Mathematical Foundations

### Properties of Good Procedural Generation

1. **Continuity** - Small movements produce small changes
2. **Variety** - Different areas feel unique
3. **Detail** - Self-similar patterns at different scales
4. **Efficiency** - Fast computation for any coordinate
5. **Controllability** - Parameters affect output predictably

### Why Seeded Generation Works

```
Seed + Position + Frame
    ↓
  Hash
    ↓
Deterministic output that appears random
    ↓
Reproducible yet organic-feeling worlds
```

## Troubleshooting Common Issues

### Artifacts and Banding

```
Seen: Visible grid pattern in terrain
Cause: Noise interpolation issues
Fix: Increase smoothstep quality or use better interpolation
```

### Repetition

```
Seen: Same pattern repeating
Cause: Hash period too small
Fix: Use larger hash size (64-bit instead of 32-bit)
```

### Performance Drops

```
Seen: Framedrops in certain areas
Cause: Complex noise calculation
Fix: Cache results, use lookup tables
```

## Integration with Brainfuck

Brainfuck programs generate:

- Raw procedural seeds
- Pattern parameters
- Terrain modifiers
- Animation sequences

The interpreter executes BF code, outputs values, which feed into the generation pipeline.

---

This procedural system creates an infinite, deterministic, beautiful universe from simple mathematical principles!
