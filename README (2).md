# TDLN Translator Suite

Transform policy statements into canonical TDLN Core AST with cryptographic proofs.

## Two Approaches

| | DSL Parser | NL Translator |
|---|---|---|
| **Input** | Formal grammar | Natural language |
| **Determinism** | ✅ 100% | ❌ Não garantido |
| **LLM Required** | ❌ Não | ✅ Sim (ou pattern matching) |
| **Use Case** | Produção | Prototipagem |

**Recommended Workflow:**
```
NL (intenção) → [Local/LLM] → DSL (revisável) → [Parser] → Core (determinístico)
```

## Overview

This implements the NL→Core translator from the TDLN (Truth-Determining Language Normalizer) specification. It converts policy statements into:

1. **Semantic Extraction** - LLM-powered parsing of conditions, subjects, and actions
2. **AST Construction** - PolicyBits, Compositions, and SemanticUnits
3. **Translation Proof** - Cryptographic hash chain proving each transformation step
4. **Evaluation Engine** - Execute policies against context

## Files

- `tdln_dsl.py` - **DSL Parser** - Formal grammar, 100% deterministic (recommended)
- `tdln_hybrid.py` - **Hybrid translator** - DSL + NL→DSL conversion
- `tdln_nl_translator.py` - NL translator with pattern matching
- `tdln_llm_translator.py` - NL translator with Claude API
- `tdln_translator_demo.jsx` - React component for browser demo
- `examples.tdln` - Example policies in DSL format

## DSL Syntax (Recommended)

```tdln
@policy policy_name
@description "Human readable description"

when condition_name:
    expression

when another_condition:
    expression

compose all|any|majority(cond1, cond2, ...) -> output_name
```

### Expression Syntax

```tdln
# Comparisons
user.account_type == "premium"
user.balance > 100
user.role != "banned"

# Negation
not file.is_restricted

# Logical operators
expr1 and expr2
expr1 or expr2

# Membership
"beta" in user.groups

# Parentheses for grouping
(user.role == "admin") or (user.level > 5 and user.verified == true)
```

### Complete Example

```tdln
@policy premium_download
@description "Premium users can download if quota available and file not restricted"

when is_premium:
    user.account_type == "premium"

when has_quota:
    user.download_quota > 0

when file_allowed:
    not file.is_restricted

compose all(is_premium, has_quota, file_allowed) -> allow_download
```

## Quick Start

### DSL Parsing (Recommended - 100% Deterministic)

```python
from tdln_dsl import TDLN_DSL, DSLEvaluator

dsl = TDLN_DSL()

source = '''
@policy kyc_withdrawal
@description "KYC users can withdraw if balance > 100"

when kyc_verified:
    user.kyc_status == "verified"

when has_balance:
    user.balance > 100

compose all(kyc_verified, has_balance) -> allow_withdrawal
'''

unit, proof = dsl.parse(source)

print(f"Policy: {unit.name}")
print(f"Hash: {unit.source_hash[:16]}...")
print(f"Deterministic: {proof['deterministic']}")  # Always True

# Evaluate
evaluator = DSLEvaluator(unit)
results = evaluator.evaluate({
    "user": {"kyc_status": "verified", "balance": 500}
})

for name, result in results.items():
    print(f"  {name}: {result}")
```

### Hybrid: NL → DSL → Core (Assisted)

```python
from tdln_hybrid import HybridTranslator, LocalDSLGenerator

# Generate DSL from natural language (no LLM required)
generator = LocalDSLGenerator()
dsl = generator.generate("Premium users can download if they have quota")

print("Review generated DSL:")
print(dsl)

# Parse the reviewed DSL
translator = HybridTranslator()
unit, proof = translator.from_dsl(dsl)
```

### Python (Pattern Matching Only)

```python
from tdln_nl_translator import NLTranslator, TDLNEvaluator

translator = NLTranslator()

# Translate natural language to TDLN Core
text = "Premium users can download files if they have quota and file is not restricted"
unit, proof = translator.translate(text, use_llm=False)

print(f"Policy: {unit.name}")
print(f"Hash: {unit.source_hash[:16]}...")
print(f"Conditions: {len([p for p in unit.policies if p.node_type.value == 'policy_bit'])}")

# Evaluate against context
evaluator = TDLNEvaluator(unit)
evaluator.set_context({
    "user": {"account_type": "premium", "quota": 10},
    "file": {"is_restricted": False}
})
results = evaluator.evaluate_all()

for pid, (result, info) in results.items():
    print(f"  {info.get('policy', pid)}: {result}")
```

### Python (With Claude API)

```python
import os
os.environ["ANTHROPIC_API_KEY"] = "your-api-key"

from tdln_llm_translator import LLMTranslator

translator = LLMTranslator(use_llm=True)
unit, proof = translator.translate("Users can withdraw if KYC-verified and balance > 100")

# The LLM will correctly extract:
# - is_kyc_verified: user.kyc_verified == true
# - balance_over_100: user.balance > 100
# - composition: ALL (AND)
```

### React Component

The JSX file creates an interactive demo that:
1. Takes natural language input
2. Calls Claude API for semantic extraction
3. Builds TDLN Core AST
4. Generates translation proof
5. Allows testing policies against custom context

## Architecture

```
Natural Language
       ↓
┌──────────────────┐
│ Semantic Extract │  ← Claude API or pattern matching
│ (conditions,     │
│  subjects,       │
│  composition)    │
└────────┬─────────┘
         ↓
┌──────────────────┐
│ AST Construction │  ← PolicyBit, PolicyComposition, SemanticUnit
└────────┬─────────┘
         ↓
┌──────────────────┐
│ Canonicalization │  ← Normalize, sort, simplify
└────────┬─────────┘
         ↓
┌──────────────────┐
│ Translation Proof│  ← Hash chain: source → extraction → ast → canonical
└──────────────────┘
```

## Expression Format

TDLN Core uses a simple expression AST:

```json
// Binary comparison
{
  "type": "binary",
  "operator": "GT",
  "left": {"type": "context_ref", "path": ["user", "balance"]},
  "right": {"type": "literal", "value": 100}
}

// Negation
{
  "type": "unary", 
  "operator": "NOT",
  "argument": {"type": "context_ref", "path": ["file", "is_restricted"]}
}
```

Operators: `EQ`, `NEQ`, `GT`, `LT`, `GTE`, `LTE`, `IN`, `AND`, `OR`, `NOT`, `EXISTS`

## Policy Composition

Multiple conditions can be composed:

- **ALL** - All conditions must be true (AND)
- **ANY** - Any condition must be true (OR)
- **MAJORITY** - More than 50% must be true
- **WEIGHTED** - Weighted sum exceeds threshold

## Translation Proof

Each translation produces a cryptographic proof:

```json
{
  "source_text": "Premium users can download...",
  "source_hash": "f55fd60c6409...",
  "target_core_hash": "8891c6bba907...",
  "steps": [
    {
      "sequence": 1,
      "transformation": "semantic_extraction",
      "input_hash": "f55fd60c6409...",
      "output_hash": "e594f8e5074f...",
      "rule_applied": "claude_llm_extraction"
    },
    {
      "sequence": 2,
      "transformation": "ast_construction",
      "input_hash": "e594f8e5074f...",
      "output_hash": "8891c6bba907...",
      "rule_applied": "extraction_to_ast_mapping"
    }
  ]
}
```

## Example Policies

| Input | Extracted Conditions |
|-------|---------------------|
| "Premium users can download files" | `user.account_type == "premium"` |
| "Users with balance > 100 can withdraw" | `user.balance > 100` |
| "Block if file restricted or user banned" | `file.is_restricted OR user.is_banned` |
| "Allow if verified AND in beta group" | `user.is_verified AND "beta" IN user.groups` |

## Integration with TDLN Ecosystem

This translator is part of the larger TDLN stack:

1. **NL→Core Translator** (this) - Convert intentions to canonical AST
2. **TDLN-Chip** - Compose policies into semantic circuits
3. **Materialization Drivers** - Compile to Python, Verilog, SQL, etc.
4. **Ledger** - Append-only record of all translations and decisions
5. **DNA Anchor** - Long-term truth storage via Merkle roots

## License

MIT
