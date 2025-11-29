#!/bin/bash
# init_ritual.sh: Sets up the Rust and Circom development environment.

set -e # Exit immediately if a command exits with a non-zero status

CIRCUIT_NAME="SacredSigil"
CIRCUIT_PATH="circuits/${CIRCUIT_NAME}.circom"
BUILD_DIR="circuits/build"

echo "--- Initializing Veritas Sīgillāre Environment (Rust/Circom) ---"

# 1. Check for Rust and Cargo
if ! command -v cargo &> /dev/null
then
    echo "Error: Rust and Cargo are not installed."
    echo "Please install Rust via rustup."
    exit 1
fi
echo "Rust/Cargo confirmed."

# 2. Check for Circom and Compile Circuit
if ! command -v circom &> /dev/null
then
    echo "Warning: Circom is not installed. Skipping circuit compilation."
else
    echo "Compiling Circom circuit: ${CIRCUIT_NAME}.circom"
    mkdir -p ${BUILD_DIR}
    
    # Compile the circuit: --wasm generates the prover, --r1cs generates the constraint system
    circom ${CIRCUIT_PATH} --r1cs --wasm --output ${BUILD_DIR}
    
    echo "Circuit compiled successfully to ${BUILD_DIR}/"
fi

# 3. Build the Rust CLI
echo "Compiling the Veritas Sīgillāre CLI..."
cargo build --package cli

echo "CLI compilation complete. Executable is at target/debug/cli."
echo "Environment setup complete. Forging ahead, Architect."
