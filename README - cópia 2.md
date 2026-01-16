# Tensor Engine (LogLineOS · CPU Backend)

This is a robust, auditable tensor execution engine for CPU (x86), designed to integrate directly with `span:type=tensor_op` spans in LogLineOS.

---

## ✅ Features

- Matrix operations: `matmul`, `add`, `relu`
- Full CPU-native execution (float32)
- Span-driven execution (`span:type=tensor_op`)
- Tensor file format `.tensor` (portable binary)
- CLI executor with Makefile
- Separated architecture for x86 and ARM (Mac M1)

---

## 📦 Project Structure

```
include/             # Public headers
src/
  shared/            # Shape validation, tensor file I/O
  cpu_x86/           # Backend for Ubuntu x86_64
  cpu_arm/           # (Placeholder for Apple Silicon)
tensors/             # Sample tensors (x, W, bias)
examples/            # Sample spans (YAML)
```

---

## 🛠 Build (Ubuntu / x86)

```bash
make
./test_x86 matmul tensors/x.tensor tensors/matmul_result.tensor tensors/W.tensor
./test_x86 add tensors/matmul_result.tensor tensors/z.tensor tensors/bias.tensor
```

---

## 🧪 Tensor Files

All tensors are binary files with this layout:

```
+ ID[64B] + rows(4) + cols(4) + channels(4) + dtype[8B] + float32[] data
```

---

## 📄 Sample Spans

```yaml
id: span_001
type: tensor_op
op: matmul
input_1: tensors/x.tensor
input_2: tensors/W.tensor
output: tensors/matmul_result.tensor
```

```yaml
id: span_002
type: tensor_op
op: add
input_1: tensors/matmul_result.tensor
input_2: tensors/bias.tensor
output: tensors/z.tensor
```

---

## 📚 License

Institutional use under LogLineOS. Reversible, auditable, and span-driven.