# Tensor Engine LogLineOS – Institutional Runtime

This system implements a complete CPU/GPU-native tensor execution framework for LogLineOS using constitutional spans, custom `.tensor` formats, and `.logline` audit trails.

---

## 📦 Directory Structure

```
tensor_engine/
├── tensors/                  # Binary input tensors (.tensor)
├── spans/                    # Audit spans (.logline) for validation and benchmarks
├── src/
│   ├── cpu_arm/              # ARM64 kernels (Apple Silicon)
│   ├── cpu_x86/              # Linux x86 kernels
│   ├── shared/               # Format parsers, shape utils
├── include/                  # Header files (C interface)
├── kernels/                  # GPU Metal kernels (.metal)
├── examples/                 # YAML spans for runtime execution
├── Makefile*                 # Build systems (x86, ARM, runtime)
└── README_SYSTEM.md          # This document
```

---

## ✅ Build Instructions

### Linux (x86_64)

```bash
make -f Makefile
```

### macOS Apple Silicon (M1/M2)

```bash
make -f Makefile_arm
```

### LogLine Runtime Execution

```bash
make -f Makefile_runlogline_arm      # or Makefile_runlogline for Linux
./run_logline spans/validate_gpu_vs_cpu.logline
```

---

## 🔢 Tensor Format (.tensor)

Each `.tensor` file is a binary file with the following layout:

- 64 bytes: ID string (padded)
- 3 x int32: rows, cols, channels
- float32[rows * cols * channels]: data

> Use `parse_tensor_bin()` to load, validate and operate.

---

## 📊 Audit Format (.logline)

Each `.logline` file contains a list of spans, one per block:

```
span:id=benchmark_matmul
span:type=benchmark
op=matmul
latency_ms=0.0132
success=true
```

Or:

```
span:id=validate_add
span:type=validation
op=add
max_error=0.0
avg_error=0.0
pass=true
```

---

## 📜 Examples

```bash
# Run span validation
./run_logline spans/validate_gpu_vs_cpu.logline

# Benchmark latency
./run_logline spans/benchmark_latency.logline
```

---

## 🔧 GPU Support

Currently only `matmul.metal` (Metal) is implemented. Add more `.metal`, `.cl`, `.cu` files to `kernels/`.

---

## 🧠 Authors

- Engine: Daniel Amarilho, 2025
- LogLineOS Runtime Constitution
- Backends: CPU ARM + x86, GPU Metal

Licensed under the LogLine Institutional Protocol.

