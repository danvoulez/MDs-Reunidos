# LogLine Trust — Invariants (v1)

- Same bytes, same hash, same truth (canonical JSON → BLAKE3).
- Every decision references prior spans (chain of custody).
- Redaction by append-only counter-facts (no mutation).
- Fail-closed by policy (no proof → no run).
- Keys and rotations are announced with spans.
- Energy and impact are measured and published as spans.
- Public challenge path; responses are signed and append-only.
