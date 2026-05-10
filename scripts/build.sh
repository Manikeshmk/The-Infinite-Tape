#!/bin/bash
# Build script for The Infinite Tape

set -e

echo "╔════════════════════════════════════════╗"
echo "║  The Infinite Tape - Build Script     ║"
echo "╚════════════════════════════════════════╝"

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m'

# Parse arguments
BUILD_TYPE=${1:-release}
PROFILE=${2:-default}

echo -e "${BLUE}Build Type: ${BUILD_TYPE}${NC}"

# Clean previous builds (optional)
if [ "$BUILD_TYPE" = "clean" ]; then
    echo -e "${BLUE}Cleaning previous builds...${NC}"
    cargo clean
    BUILD_TYPE="release"
fi

# Build
case $BUILD_TYPE in
    debug)
        echo -e "${BLUE}Building debug version...${NC}"
        cargo build
        echo -e "${GREEN}✓ Debug build complete!${NC}"
        echo "Run with: ./target/debug/infinite-tape --mode explore"
        ;;
    release)
        echo -e "${BLUE}Building optimized release version...${NC}"
        cargo build --release
        echo -e "${GREEN}✓ Release build complete!${NC}"
        echo "Run with: ./target/release/infinite-tape --mode explore"
        ;;
    test)
        echo -e "${BLUE}Building and running tests...${NC}"
        cargo test --release
        echo -e "${GREEN}✓ All tests passed!${NC}"
        ;;
    bench)
        echo -e "${BLUE}Building for benchmarks...${NC}"
        cargo build --release
        echo -e "${GREEN}✓ Ready for benchmarks!${NC}"
        echo "Run with: ./target/release/infinite-tape --mode benchmark"
        ;;
    docker)
        echo -e "${BLUE}Building Docker image...${NC}"
        docker build -t infinite-tape:latest .
        echo -e "${GREEN}✓ Docker image built!${NC}"
        echo "Run with: docker run -it infinite-tape:latest"
        ;;
    *)
        echo "Usage: $0 [debug|release|clean|test|bench|docker]"
        exit 1
        ;;
esac

echo ""
echo -e "${GREEN}Build completed successfully!${NC}"
