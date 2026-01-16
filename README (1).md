# TDLN Natural Language → Core Translator

Transform natural language policy statements into canonical TDLN Core AST with cryptographic proofs.

## Overview

This implements the NL→Core translator from the TDLN (Truth-Determining Language Normalizer) specification. It converts human-readable policy statements into:

1. **Semantic Extraction** - LLM-powered parsing of conditions, subjects, and actions
2. **AST Construction** - PolicyBits, Compositions, and SemanticUnits
3. **Translation Proof** - Cryptographic hash chain proving each transformation step
4. **Evaluation Engine** - Execute policies against context

## Files

- `tdln_nl_translator.py` - Core translator with local pattern matching
- `tdln_llm_translator.py` - Enhanced translator with Claude API integration  
- `tdln_translator_demo.jsx` - React component for browser-based demo

## Quick Start

### Python (Local Pattern Matching)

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
