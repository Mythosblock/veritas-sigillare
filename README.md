# Veritas Sigillare

Ritual A-KDF and ECC Sigil Engine in Rust.

## Overview

This project implements:

- Ritual A-KDF (key derivation using zodiac/sacred salt)
- Private Sigil generation (K_Sigil)
- ECC keypair generation (Secret & Public Sigil)
- CLI for ritual-based cryptography

Think of this as a cryptographic watermarking engine with symbolic alignment.

---

## Build

Make sure you have Rust installed:

```bash
rustup update
cargo clean
cargo build
