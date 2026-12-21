# Project SY — Canonical Byte-Level ABI Specification (Round 3)

**Document Identifier:** `ROUND3_CANONICAL_BYTE_ABI_SPEC.md`  
**Governance Ticket:** `TICKET-CENTCOM-SY-CONFORMANCE-001` (Part B)  
**Author:** `@pqc-smart-contract-engineer`  
**Status:** FROZEN BEDROCK SPECIFICATION  
**Target Repository:** `/Users/edmondwebb/sovereign-vault/project_sy/specifications/ROUND3_CANONICAL_BYTE_ABI_SPEC.md`  

---

## 1. Scope & Normative References

This specification establishes the canonical byte-level Application Binary Interface (ABI), deterministic serialization scheme, cryptographic commitment formulas, and Post-Quantum Cryptography (PQC) primitive mappings for Project SY across Layer 0, Layer 1, and Layer 2.

### 1.1 Normative Standards
- **RFC 8785:** JSON Canonicalization Scheme (JCS)
- **NIST FIPS 203:** Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM)
- **NIST FIPS 204:** Module-Lattice-Based Digital Signature Standard (ML-DSA)
- **NIST FIPS 205:** Stateless Hash-Based Digital Signature Standard (SLH-DSA)
- **FIPS 180-4:** Secure Hash Standard (SHA-256)
- **FIPS 202:** SHA-3 Standard: Permutation-Based Hash and Extendable-Output Functions (SHA3-256 / SHAKE-256)
- **Lean 4 Grounding:** Certified against the 34-theorem bedrock kernel (`Atom22`, `Reg10`, $S_3$, `231`-gates)

---

## 2. Deterministic Serialization: RFC 8785 JSON Canonicalization Scheme (JCS)

All off-chain and on-chain payload serialization for Project SY state objects, extracted primitives, and cryptographic envelopes MUST conform strictly to **RFC 8785**.

### 2.1 Canonical Serialization Invariants
1. **Encoding:** Pure UTF-8 without Byte Order Mark (BOM).
2. **Object Key Sorting:** Dictionary/object member keys MUST be sorted in lexicographical order based on UCS Transformation Format-8 (UTF-8) code units.
3. **Whitespace:** Zero insignificant whitespace. No whitespace between key/value separators (`:`), item separators (`,`), or structural brackets (`{`, `}`, `[`, `]`).
4. **Number Representation:**
   - Integers MUST be represented in standard decimal without leading zeroes (e.g., `42`, not `042`).
   - Floats/Exponential notation MUST adhere to ECMAScript standard specification as required by RFC 8785 Section 3.2.2.3. NaN, Infinity, and -Infinity are strictly prohibited.
5. **String Escaping:**
   - Only quotation mark (`"`, U+0022), reverse solidus (`\`, U+005C), and control characters (U+0000 through U+001F) MUST be escaped.
   - Unicode code points above U+001F MUST be emitted directly as raw UTF-8 bytes (e.g., Hebrew glyphs `א-ת` must NOT be escaped as `א`).

---

## 3. Strict Deterministic Tuple Hashing

Every extracted primitive, state relation, and invariant assertion is bound to a content-addressed 256-bit identifier.

### 3.1 Tuple Hash Formula
```
tuple_hash = SHA-256(JCS(payload))
```

Where:
- `payload`: The JSON state object containing all semantic arguments of the primitive.
- `JCS(·)`: The RFC 8785 transformation emitting an invariant byte array.
- `SHA-256(·)`: Standard FIPS 180-4 32-byte digest emitted as lowercase 64-character hexadecimal or raw 32 bytes on-chain.

### 3.2 Provenance Spans
For auditability and Zero-Knowledge (ZK) witness proofs:
- `byte_start` and `byte_end` MUST represent strictly 0-indexed **UTF-8 octet offsets** into the source chunk.
- JavaScript UTF-16 code units or unicode character counts are explicitly non-conformant.
- Verification precondition:
  ```
  slice(chunk_bytes, byte_start, byte_end) == verbatim_hebrew
  ```

---

## 4. Closing Spec Line 118: Canonical 256-Bit שם אחד Digest Specification

Section 1.4 and Section 3.2 (Line 118) of `ROUND2_DEDUCTIVE_PRIMITIVES_SPEC.md` leave the terminal reduction:
```
ונמצא כל היצור יוצא בשם אחד
```
unspecified regarding bit-length, collision bounds, and inverse function.

### 4.1 Engineering Axiom
`שם אחד` is mathematically and architecturally specified as a **one-way cryptographic state commitment**, NOT a lossless reversible encoding. It provides an unforgeable, collision-resistant 256-bit summary of the entire 22-letter rotational cycle and 231-gate state graph.

### 4.2 Mathematical Definition
```
ShemEchad = SHA3-256("SY_SHEM_ECHAD_V1:" || JCS(StateGraph))
```

Where:
- **Hash Function:** NIST FIPS 202 SHA3-256 (providing 128-bit quantum collision resistance and 256-bit preimage resistance against Grover's algorithm).
- **Domain Separator:** ASCII string `"SY_SHEM_ECHAD_V1:"` (`0x53 0x59 0x5F 0x53 0x48 0x45 0x4D 0x5F 0x45 0x43 0x48 0x41 0x44 0x5F 0x56 0x31 0x3A`, 17 bytes).
- **Collision Bound:** Classical security level = 2^128; Quantum security level = 2^85.3 against quantum collision finders (Brassard-Høyer-Tapp).
- **Irreversibility:** No algebraic inverse function exists; state expansion requires verified witness path revelation.

---

## 5. Post-Quantum Cryptography (FIPS) Mapping Matrix

| Layer / Architectural Component | Deduced Source Primitive | Standard Primitive | Parameters / Security Level | Functionality & Rationale |
| :--- | :--- | :--- | :--- | :--- |
| **Layer 0: Transport & Session** | `יה"ו` (6-permutation $S_3$ seals) + `באמצע` | **FIPS 203 (ML-KEM)** | **ML-KEM-768** (Security Category 3) / **ML-KEM-1024** (Category 5) | Session key encapsulation across gossip channels and mesh nodes. Eliminates "Harvest Now, Decrypt Later". |
| **Layer 1: Custody & Lineage** | `מסר` / `קבל` (Custody chain) & `מוגה` collation | **FIPS 204 (ML-DSA)** | **ML-DSA-65** (Security Category 3) | Multi-signature collation and peer-to-peer data provenance proofs. |
| **Layer 1: Covenant & Finality** | `ברית` (Covenant anchors) & `חתם` / `חותם` | **FIPS 204 (ML-DSA)** | **ML-DSA-87** (Security Category 5) | Block header signing, state-root finality sealing, and validator set rotation. |
| **Layer 1: Genesis & Master Anchor** | Root Sovereign Anchor | **FIPS 205 (SLH-DSA)** | **SLH-DSA-SHAKE-256f** (Category 5) | Long-lived trust root anchor. Stateless hash-based signatures immune to lattice advances. |
| **Layer 2: Multi-Witness Execution** | `עדים נאמנים` (`עולם`, `שנה`, `נפש`) | **FIPS 204 (ML-DSA)** | **ML-DSA-65** (Security Category 3) | 3-of-3 concurrent state attestation across space, time, and actor domains. |
| **State Traps & Halt Invariants** | `עשר ולא תשע` (`Reg10` bounds), `בלימה` | Deterministic Bytecode Traps | Opcode-level halt/revert | Zero-gas deterministic execution failure on out-of-bounds register states. |

---

## 6. EVM Execution Architecture & Precompile Layout

To enable immediate L2 deployment on EVM-compatible execution engines (OP-Stack / Nitro forks), native PQC operations are mapped to reserved precompile addresses with fixed calldata byte layouts.

### 6.1 Precompile Address Assignments
- `0x0900`: `ML_DSA_65_VERIFY` (FIPS 204 Signature Verification)
- `0x0901`: `ML_DSA_87_VERIFY` (FIPS 204 Signature Verification)
- `0x0910`: `ML_KEM_768_ENCAPSULATE` (FIPS 203 Public Key Encapsulation)
- `0x0911`: `ML_KEM_768_DECAPSULATE` (FIPS 203 Private Key Decapsulation)
- `0x0920`: `SY_SHEM_ECHAD_COMMIT` (Native State Graph 256-Bit Reduction)

---

### 6.2 Precompile Specification: `0x0900` (`ML_DSA_65_VERIFY`)

#### Calldata Byte Layout
Total calldata length: **5,280 bytes** (Fixed-length ABI encoding):
- `[0x0000 : 0x0020]` (32 bytes): `message_digest` (SHA-256 or SHA3-256 payload digest).
- `[0x0020 : 0x0D00]` (3,296 bytes): `signature` (ML-DSA-65 signature bytes).
- `[0x0D00 : 0x14A0]` (1,952 bytes): `public_key` (ML-DSA-65 public key bytes).

#### Return Value
- Success / Valid Signature: `0x0000000000000000000000000000000000000000000000000000000000000001` (32 bytes representing `uint256(1)`).
- Invalid Signature: `0x0000000000000000000000000000000000000000000000000000000000000000` (32 bytes representing `uint256(0)`).
- Malformed Calldata (Length != 5,280 bytes): Revert (`0xFD`).

#### Gas Metering
- **Base Gas:** `45,000 gas` + calldata copy cost.

---

### 6.3 Precompile Specification: `0x0910` (`ML_KEM_768_ENCAPSULATE`)

#### Calldata Byte Layout
Total calldata length: **1,216 bytes**:
- `[0x0000 : 0x04A0]` (1,184 bytes): `recipient_public_key` (ML-KEM-768 public key).
- `[0x04A0 : 0x04C0]` (32 bytes): `ephemeral_entropy` (Explicit 256-bit randomness seed for deterministic testability and reproducibility).

#### Return Value
Total return length: **1,120 bytes**:
- `[0x0000 : 0x0440]` (1,088 bytes): `ciphertext` (Encapsulated shared secret).
- `[0x0440 : 0x0460]` (32 bytes): `shared_secret` (Derived 256-bit symmetric key).

#### Gas Metering
- **Base Gas:** `28,000 gas`.

---

### 6.4 Precompile Specification: `0x0911` (`ML_KEM_768_DECAPSULATE`)

#### Calldata Byte Layout
Total calldata length: **3,488 bytes**:
- `[0x0000 : 0x0440]` (1,088 bytes): `ciphertext`.
- `[0x0440 : 0x0DA0]` (2,400 bytes): `private_key` (ML-KEM-768 secret key).

#### Return Value
- `[0x0000 : 0x0020]` (32 bytes): `shared_secret`.

#### Gas Metering
- **Base Gas:** `32,000 gas`.

---

### 6.5 Precompile Specification: `0x0920` (`SY_SHEM_ECHAD_COMMIT`)

#### Calldata Byte Layout
- `[0x0000 : end]` (Dynamic length): `JCS_state_graph_bytes`.

#### Execution Semantics
Executes Section 4.2 domain-separated hashing over calldata:
```
Return = SHA3-256("SY_SHEM_ECHAD_V1:" || calldata)
```

#### Return Value
- `[0x0000 : 0x0020]` (32 bytes): 256-bit canonical state root.

#### Gas Metering
- **Base Gas:** `3,000 gas` + `30 gas` per 32-byte word.

---

## 7. Compliance & Test Vector Requirement

All compiler toolchains and node implementations MUST validate their serialization and verification outputs against:
1. NIST PQC Known Answer Tests (KAT) for FIPS 203 (ML-KEM) and FIPS 204 (ML-DSA).
2. RFC 8785 Appendix A test suite for JSON Canonicalization.
3. The deterministic golden test vectors certified by `@discrete-math` and recorded in `ROUND2_CLEAN_DEDUCTION_CATALOG.json`.
