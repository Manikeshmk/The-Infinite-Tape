# Contributing to The Infinite Tape

First off, thank you for considering contributing to The Infinite Tape! It's people like you that make this project such a great tool.

## Code of Conduct

This project and everyone participating in it is governed by our Code of Conduct. By participating, you are expected to uphold this code.

### Our Standards

- Use welcoming and inclusive language
- Be respectful of differing opinions and experiences
- Accept constructive criticism gracefully
- Focus on what is best for the community
- Show empathy towards other community members

## How Can I Contribute?

### Reporting Bugs

**Before creating bug reports**, please check if the issue has already been reported. When creating a bug report, include as many details as possible:

```
**Describe the bug**
A clear and concise description of what the bug is.

**To Reproduce**
Steps to reproduce the behavior:
1. Run '...'
2. Navigate to '...'
3. See error

**Expected behavior**
What you expected to happen.

**Actual behavior**
What actually happened.

**Environment**
- OS: [Windows 10, Ubuntu 20.04, macOS 12]
- Rust version: [run `rustc --version`]
- Terminal: [Windows Terminal, iTerm2, etc.]

**Additional context**
Add any other context about the problem here.
```

### Suggesting Enhancements

Enhancement suggestions are tracked as GitHub issues. When creating an enhancement suggestion, include:

- **Use case**: Why would this enhancement be useful?
- **Proposed solution**: How should this work?
- **Alternative solutions**: Have you considered anything else?
- **Additional context**: Any other relevant information

### Pull Requests

**Process**:

1. Fork the repo
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

**Guidelines**:

- Follow the code style of the project
- Include appropriate test cases
- Update documentation for new features
- Add commits that are logically separated
- Write clear, descriptive commit messages

## Development Setup

### Clone and Prepare

```bash
git clone https://github.com/Manikeshmk/BrainFuck.git
cd BrainFuck
cargo build
```

### Create a Feature Branch

```bash
git checkout -b feature/your-feature-name
```

### Make Your Changes

```bash
# Edit files
nano src/main.rs

# Test
cargo test

# Build
cargo build --release

# Manual testing
./target/release/infinite-tape --mode explore
```

### Commit and Push

```bash
git add .
git commit -m "Add feature: description"
git push origin feature/your-feature-name
```

## Contribution Areas

### Bug Fixes

- Look for issues labeled `bug`
- Create a fix with test coverage
- Reference the issue in your PR

### Documentation

- Grammar/spelling improvements
- Clearer explanations
- Additional examples
- Translation contributions

### New Brainfuck Generators

```
1. Create `brainfuck/yourname.bf`
2. Test with: infinite-tape --mode debug --program brainfuck/yourname.bf
3. Document with comments
4. Add to examples/README.md
5. Submit PR
```

Example structure:

```brainfuck
# Your Generator Name
# Description of what it generates
# Output: What it produces

# Implementation
+++[>+++<-]>.  # Generate pattern

# Documentation string:
# This program generates...
```

### Performance Improvements

- Optimize hot loops
- Reduce allocations
- Improve memory usage
- Profile before/after benchmarks

Submit with:

```
Benchmark before:  X instructions in Yms
Benchmark after:   X instructions in Zms
Improvement: N%
```

### Features and Enhancements

- New rendering modes
- Additional CLI options
- Universe generation algorithms
- Educational features

## Code Style

### Rust Conventions

```rust
// Use meaningful names
let universe_seed = 42;

// Document public APIs
/// Generates a new universe with deterministic seeding
pub fn new(seed: u64) -> Self { }

// Follow Rust naming conventions
fn generate_cell()      // snake_case for functions
struct Universe {}      // PascalCase for types
const MAX_MEMORY: usize // SCREAMING_SNAKE_CASE for constants

// Use meaningful error messages
Err("Execution limit exceeded".to_string())
```

### Comments

```rust
// Single line comment for quick notes

/// Documentation comment for public APIs
///
/// Explains what the function does, why, and how to use it

// Section comments for major code blocks
// ===== Memory Initialization =====
```

### Formatting

Use `rustfmt` for automatic formatting:

```bash
cargo fmt
```

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run integration tests
cargo test --test integration_tests
```

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brainfuck_execution() {
        let mut interpreter = BrainfuckInterpreter::new("++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.");
        interpreter.execute().unwrap();
        assert_eq!(interpreter.get_output(), "Hello World!\n");
    }
}
```

## Documentation Style

### Markdown

```markdown
# Main Heading

## Subheading

### Smaller heading

**Bold text** for emphasis
`code` for inline code

### Code blocks

\`\`\`rust
// Code here
\`\`\`

### Lists

- Item 1
- Item 2
  - Nested item

### Links

[Link text](url)
```

### Docstrings

````rust
/// One line summary
///
/// Longer description explaining the function/type in detail.
/// Include examples when appropriate.
///
/// # Examples
///
/// ```
/// let x = function();
/// ```
///
/// # Errors
///
/// Describes what errors can occur
///
/// # Panics
///
/// Describes when the function might panic
````

## Branching Model

### Branch Naming

- `feature/name` - New features
- `fix/name` - Bug fixes
- `docs/name` - Documentation
- `chore/name` - Maintenance
- `perf/name` - Performance improvements

### Main Branches

- `main` - Production-ready code
- `develop` - Development branch (if created)

## Commit Messages

### Format

```
Type: Brief description (50 chars or less)

Longer explanation if needed. Wrap at 72 characters.
Explain WHY the change is needed, not just WHAT changed.

Fixes #issue_number
References #related_issue
```

### Types

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation
- `style:` Code style (formatting, missing semicolons)
- `refactor:` Code refactoring
- `perf:` Performance improvement
- `test:` Adding/updating tests
- `chore:` Maintenance tasks

### Examples

```
feat: Add procedural cave generation

Implement cellular automata-based cave system generation
with deterministic seeding for reproducibility.

Fixes #42

---

fix: Memory leak in loop map precomputation

Changed HashMap to use arena allocation to prevent
memory leaks during large program execution.

References #85
```

## Review Process

1. **Automated Checks**
   - Rust formatting (`cargo fmt`)
   - Clippy linting (`cargo clippy`)
   - Compilation (`cargo build`)
   - Tests (`cargo test`)

2. **Code Review**
   - At least one maintainer review
   - Feedback incorporated
   - Discussion of design decisions

3. **Testing**
   - All tests passing
   - Manual verification where needed
   - Performance verified

4. **Merge**
   - Squash into logical commits
   - Add to CHANGELOG
   - Close related issues

## Maintainer Responsibilities

Maintainers have responsibilities:

- Review PRs in timely manner
- Provide constructive feedback
- Test contributions thoroughly
- Maintain code quality
- Foster welcoming community

## Questions?

- Check existing documentation
- Review closed issues for similar questions
- Open a discussion issue
- Join community chat (if available)

## Recognition

Contributors will be:

- Listed in CONTRIBUTORS.md
- Mentioned in release notes
- Recognized in project documentation

---

Thank you for contributing to The Infinite Tape! 🚀

Your contributions make this project better for everyone.
