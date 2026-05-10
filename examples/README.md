# The Infinite Tape - Example Programs

This directory contains example Brainfuck programs demonstrating procedural generation concepts.

## Programs

### hello.bf
Simple Hello World program in Brainfuck. Demonstrates basic operations:
- Memory initialization via loop multiplication
- Cell incrementation and output

### stars.bf
Starfield generation - creates a field of ASCII characters representing stars.
Demonstrates:
- Loop nesting for complex patterns
- Mathematical sequences via multiplication
- Output generation from computed values

### galaxies.bf
Galaxy structure generator - creates spiral-like patterns.
Demonstrates:
- Multi-level nesting
- Pattern creation from mathematical relationships

### caves.bf
Cellular automata-inspired cave generator.
Demonstrates:
- State management through memory cells
- Complex branching logic
- Pattern generation from simple rules

### terrain.bf
Procedural terrain with height variations.
Demonstrates:
- Height-based generation
- Pattern differentiation (peaks vs valleys)
- Iterative generation

### planets.bf
Planetary representation with rings and atmosphere.
Demonstrates:
- Concentric pattern generation
- Multi-layer output

## Running Examples

```bash
# Run a program and see output
infinite-tape --mode run --program brainfuck/hello.bf

# Debug execution with memory visualization
infinite-tape --mode debug --program brainfuck/stars.bf --slow-motion

# Benchmark all programs
infinite-tape --mode benchmark
```

## Creating Your Own

1. Write Brainfuck code using only: `> < + - . , [ ]`
2. Use comments (any other character) for documentation
3. Test with the debug mode
4. Optimize using the benchmark mode

## Performance Tips

- Minimize nested loops
- Use efficient multiplication patterns
- Keep memory allocations within reasonable bounds
- Test with smaller datasets first
