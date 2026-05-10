# Setup and Installation Guide for The Infinite Tape

## System Requirements

### Minimum

- **OS**: Linux, macOS, or Windows 10+
- **RAM**: 512 MB
- **Terminal**: ANSI color support (most modern terminals)
- **Disk**: 50 MB (Rust toolchain: 1-2 GB)

### Recommended

- **OS**: Linux or macOS
- **RAM**: 2 GB+
- **Terminal**: 80×24 or larger
- **Disk**: 3 GB (comfortable for Rust development)

## Prerequisites

### 1. Rust Toolchain

**Installation** (recommended method):

```bash
# Linux/macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows
# Download from https://www.rust-lang.org/tools/install
# Or use: winget install Rustlang.Rust.GNU
```

**Verify Installation**:

```bash
rustc --version  # Should show 1.70+
cargo --version
```

### 2. Git (Optional, for version control)

```bash
# macOS
brew install git

# Ubuntu/Debian
sudo apt-get install git

# Windows
# Download from https://git-scm.com/
```

### 3. Terminal Setup

**Ensure ANSI Color Support**:

- **Linux**: Most terminals support ANSI (xterm, GNOME Terminal, Konsole, etc.)
- **macOS**: Terminal.app or iTerm2 (recommended)
- **Windows**: Windows Terminal (recommended) or PowerShell 7+

## Installation Steps

### Option 1: Clone and Build

```bash
# Clone the repository
git clone https://github.com/Manikeshmk/BrainFuck.git
cd BrainFuck

# Build release version
cargo build --release

# Run
./target/release/infinite-tape --mode explore
```

### Option 2: Direct Download and Build

```bash
# Download source as ZIP
# Extract to desired location

# Build
cargo build --release

# Run
./target/release/infinite-tape --mode explore
```

### Option 3: Docker (if installed)

```bash
# Build Docker image
docker build -t infinite-tape .

# Run
docker run -it infinite-tape --mode explore
```

## Build Verification

### Quick Test

```bash
# Build debug version
cargo build

# Run tutorial
cargo run -- --mode tutorial

# Run quick test
cargo run --release -- --mode benchmark
```

### Expected Output

```
╔════════════════════════════════════════╗
║   The Infinite Tape - Benchmark       ║
╚════════════════════════════════════════╝

Benchmarking stars...       ✓ ... in ...ms
Benchmarking galaxies...    ✓ ... in ...ms
Benchmarking terrain...     ✓ ... in ...ms
```

## First Run

### Tutorial Mode

```bash
./target/release/infinite-tape --mode tutorial
```

This displays:

- Brainfuck basics
- Language introduction
- Example programs
- How to get started

### Exploration Mode

```bash
# With random seed
./target/release/infinite-tape --mode explore

# With specific seed (reproducible)
./target/release/infinite-tape --mode explore --seed 12345
```

Controls appear on screen. Try:

- **W/A/S/D** - Navigate
- **Q/E** - Zoom
- **Space** - Pause
- **ESC** - Exit

### Debug Mode

```bash
./target/release/infinite-tape --mode debug --program brainfuck/hello.bf --slow-motion
```

Shows:

- Program display with current instruction highlighted
- Memory tape visualization
- Execution statistics
- Output preview

## Troubleshooting

### Build Fails with "Rust not found"

```bash
# Make sure Rust is in PATH
source $HOME/.cargo/env

# Or reinstall
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Terminal Colors Not Working

1. Check if terminal supports ANSI codes:

   ```bash
   echo -e "\x1b[32mGreen text\x1b[0m"
   ```

2. If no green text appears, upgrade terminal:
   - Windows: Install Windows Terminal
   - Linux: Try different terminal emulator
   - macOS: Use iTerm2

### "Command not found: infinite-tape"

Ensure you're using the correct path:

```bash
# From project root
./target/release/infinite-tape

# Or add to PATH
export PATH="$PATH:$(pwd)/target/release"
infinite-tape
```

### Out of Memory During Build

Your system might not have enough RAM. Try:

```bash
# Use single-threaded build (slower)
cargo build -j 1 --release
```

### Slow Build on Windows

Windows Defender scanning can slow builds. Add exception:

- Go to Windows Security → Virus & threat protection
- Manage settings → Add exclusions
- Add your project directory

## Platform-Specific Notes

### Linux

**Debian/Ubuntu**:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Run directly
./target/release/infinite-tape --mode explore
```

**Fedora**:

```bash
# Install Rust
sudo dnf install rust cargo

# Or use rustup
```

### macOS

**Using Homebrew**:

```bash
# Install Rust
brew install rust

# Run in Terminal or iTerm2
./target/release/infinite-tape --mode explore
```

### Windows

**Using WSL (Windows Subsystem for Linux)** (Recommended):

```powershell
# Install WSL2 if not present
wsl --install

# In WSL terminal
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Native Windows**:

```batch
REM In PowerShell or Command Prompt
cargo build --release
target\release\infinite-tape.exe --mode explore
```

## Post-Installation

### Create Alias (Unix-like systems)

```bash
# Add to ~/.bashrc or ~/.zshrc
alias infinite-tape='~/path/to/BrainFuck/target/release/infinite-tape'

# Reload shell
source ~/.bashrc
```

### Update Rust

```bash
# Keep Rust up to date
rustup update
```

## Next Steps

1. **Read Documentation**

   ```bash
   # View Brainfuck guide
   less docs/BRAINFUCK_GUIDE.md

   # View architecture
   less docs/ARCHITECTURE.md
   ```

2. **Explore Examples**

   ```bash
   # Run example programs
   ./target/release/infinite-tape --mode run --program brainfuck/hello.bf
   ```

3. **Create Your Own**
   - Write a new .bf program in `brainfuck/`
   - Test with debug mode
   - Benchmark performance

4. **Join the Community**
   - Share universe seeds
   - Create new generators
   - Contribute improvements

## Advanced Setup

### Development Environment

For active development:

```bash
# Install useful tools
cargo install cargo-watch      # Auto-rebuild on changes
cargo install cargo-edit       # Manage dependencies

# Watch for changes
cargo watch -x run -- --mode explore

# Run with logs
RUST_LOG=debug cargo run -- --mode explore
```

### Optimization Builds

For maximum performance:

```bash
# Profile-guided optimization (takes longer)
RUSTFLAGS="-C opt-level=3 -C target-cpu=native" cargo build --release
```

## Performance Tips

### First Run Cache

First run compiles dependencies. Subsequent runs are fast:

- First build: 2-5 minutes (depends on system)
- Incremental builds: 5-30 seconds
- Full release build: 1-2 minutes

### Faster Incremental Development

```bash
# Keep a debug build
cargo build

# Use it for testing
./target/debug/infinite-tape --mode tutorial
```

## Getting Help

### Documentation

- README.md - Overview and quick start
- docs/BRAINFUCK_GUIDE.md - Language tutorial
- docs/ARCHITECTURE.md - System design
- docs/GENERATION.md - Procedural generation
- docs/INTERPRETER.md - Interpreter implementation
- docs/RENDERING.md - Terminal rendering

### Online Resources

- [Brainfuck Wikipedia](https://en.wikipedia.org/wiki/Brainfuck)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Procedural Generation](https://en.wikipedia.org/wiki/Procedural_generation)

### Support

- Check existing issues on GitHub
- Search documentation
- Test with example programs first

## Uninstallation

If you want to remove The Infinite Tape:

```bash
# Just delete the directory
rm -rf ~/path/to/BrainFuck

# Optional: Remove Rust (if not using it for other projects)
rustup self uninstall
```

---

You're now ready to explore the infinite! 🚀

Run this to get started:

```bash
./target/release/infinite-tape --mode tutorial
```
