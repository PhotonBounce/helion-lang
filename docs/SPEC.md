# Helion Language Specification (v0.1-alpha)

> **Document:** `docs/SPEC.md`  
> **Status:** Draft — Synthesized from 8 research battalions  
> **Date:** 2026-06-30  
> **Scope:** Core language design, type system, memory model, AI integration, concurrency, security

---

## Table of Contents

1. [Introduction & Philosophy](#1-introduction--philosophy)
2. [Lexical Structure](#2-lexical-structure)
3. [Type System](#3-type-system)
4. [Memory & Ownership](#4-memory--ownership)
5. [AI-Native Integration](#5-ai-native-integration)
6. [Concurrency & Distribution](#6-concurrency--distribution)
7. [Effect System](#7-effect-system)
8. [Intent-Driven Programming](#8-intent-driven-programming)
9. [Compilation Model](#9-compilation-model)
10. [Security Model](#10-security-model)
11. [Standard Library](#11-standard-library)
12. [Developer Experience](#12-developer-experience)
13. [Formal Semantics](#13-formal-semantics)

---

## 1. Introduction & Philosophy

### 1.1 Design Principles

Helion is guided by seven fundamental principles derived from comprehensive analysis of modern programming language research and practice:

**P1: Correctness by Default.** Every Helion program is memory-safe, type-safe, and can be formally verified at compile time. Unsafe operations are possible but explicitly marked and sandboxed.

**P2: Intent Over Implementation.** Programmers express *what* they want. The compiler and AI system collaborate to generate *how*. Natural language intent is a first-class construct, not a comment.

**P3: Zero-Cost Abstraction.** Every high-level feature (effects, distribution, verification, AI integration) compiles to zero-overhead machine code. What you don't use, you don't pay for.

**P4: Distributed by Design.** Concurrency, parallelism, and distribution are intrinsic to the language, not libraries. Every function is potentially remote. Every data structure is potentially replicated.

**P5: Temporal Transparency.** Programs are reversible. Debuggers can travel backward in time. Code changes apply without restart. The execution trace is a first-class value.

**P6: AI as a Language Primitive.** Large language models, semantic search, and learned optimization are not external tools—they are intrinsic language features with typed interfaces.

**P7: Security by Capability.** Access to resources (files, network, memory, AI models) is controlled by linear capabilities that flow through the type system.

### 1.2 Relationship to Existing Languages

Helion synthesizes insights from decades of language research:

| Language | Helion Inherits | Helion Improves Upon |
|----------|----------------|----------------------|
| **Rust** | Ownership, memory safety without GC | Borrow-checker complexity, steep learning curve |
| **Mojo** | AI-first design, Python ergonomics | Closed ecosystem, incomplete verification |
| **Koka** | Algebraic effects, evidence-passing | Industrial adoption, ecosystem |
| **Lean 4** | Dependent types, metaprogramming | Accessibility for everyday programmers |
| **Idris 2** | Quantitative Type Theory, type-driven dev | Ecosystem, performance |
| **Erlang/Elixir** | Actor model, fault tolerance | Type safety, static guarantees |
| **Julia** | Differentiable programming, REPL | Compilation speed, systems programming |
| **TypeScript** | Gradual adoption, IDE integration | Soundness, runtime guarantees |
| **Zig** | Explicit allocators, comptime | Safety guarantees, borrow checking |

### 1.3 Hello, Helion

```helion
module hello;

import std::io;

// Main entry point with an IO capability
fn main(cap: &IO) {
    cap.println("Hello, Helion!");
}

// An intent-driven function
intent "greet the user by name in their preferred language"
fn greet_user(name: &str, lang: &str) -> String
    by llama-3  // AI generates implementation from intent
```

---

## 2. Lexical Structure

### 2.1 Source Files

Helion source files use the `.hel` extension. A file is a sequence of declarations. The encoding is UTF-8.

### 2.2 Keywords

```
// Control flow
fn, return, if, else, match, loop, while, for, break, continue, yield

// Types and data
struct, enum, trait, impl, type, where, const, mut, ref, let, var

// Memory and ownership
move, borrow, owned, shared, unique, linear, affine, region, arena

// Effects and capabilities
effect, handle, perform, resume, cap, capability, requires

// AI and intent
intent, by, with, model, semantic, embed, generate, verify

// Concurrency and distribution
async, await, spawn, send, recv, par, distributed, node, actor, process

// Modules and visibility
module, import, export, pub, private, internal, package

// Safety and verification
unsafe, verified, ghost, proof, invariant, assert, assume, trusted

// Temporal and reactive
live, hot, trace, rewind, snapshot, reactive, stream, signal
```

### 2.3 Identifiers and Literals

```helion
// Identifiers: Unicode letters, digits, underscores
foo, _bar, baz123, αβγ, 変数

// String literals with interpolation
"Hello, {name}!"
"""Multi-line
string"""

// Numeric literals
42          // i32 (inferred)
42u64       // u64
3.14f32     // f32
0xFF        // hexadecimal
0b1010      // binary

// Boolean and unit
true, false, ()
```

---

## 3. Type System

Helion's type system is its crown jewel. It combines **Quantitative Type Theory (QTT)** for dependent + linear typing, **gradual refinement types** for lightweight verification, **algebraic effects** for composable side effects, and **capability types** for security.

### 3.1 Core Type Hierarchy

```
Type (universe of all types)
├── Primitive Types
│   ├── Bool, Int, UInt, Float, Char, String
│   ├── Unit ()
│   └── Never !
├── Composite Types
│   ├── Struct { field: Type }
│   ├── Enum { A, B(Type) }
│   ├── Tuple (T1, T2, ...)
│   ├── Array [T; N]
│   └── Slice &[T]
├── Function Types
│   ├── fn(T) -> U (pure function)
│   ├── fn(T) requires E -> U (effectful function)
│   └── fn(T) -> U by Model (AI-generated function)
├── Advanced Types
│   ├── Ref &T, &mut T
│   ├── Owned ^T
│   ├── Linear Lin T
│   ├── Capability Cap<T>
│   ├── Refinement {x: T | predicate}
│   └── Dependent (x: T) -> U(x)
└── Type-Level Computation
    ├── Type functions
    ├── Generic parameters <T: Trait>
    └── Associated types
```

### 3.2 Quantitative Type Theory (QTT)

Helion's core is based on **Quantitative Type Theory**, which assigns a **multiplicity** to each variable binding:

| Multiplicity | Meaning | Example |
|-------------|---------|---------|
| `0` | Erased at runtime (type-level only) | Proof terms, ghost code |
| `1` | Linear (must be used exactly once) | Capabilities, file handles |
| `ω` (unrestricted) | Standard variable | Most values |
| `affine` | Use at most once | Owned values, moves |

```helion
// 0-multiplicity: erased proof
fn abs(x: Int) -> {y: Int | y >= 0} {
    if x >= 0 { x } else { -x }
}
// The proof that y >= 0 is checked at compile time but erased at runtime.

// 1-multiplicity: linear capability
fn read_file(cap: FileCap, path: &str) -> String {
    // cap is consumed (used exactly once)
    // Returns a new capability or unit
}

// ω-multiplicity: standard value
fn greet(name: &str) {
    println("Hello, {name}!");
    println("Goodbye, {name}!");  // name used twice: OK for ω
}

// affine: move semantics
fn consume_vec(v: Vec<Int>) {  // v is affine
    // v used once, then dropped
}
```

### 3.3 Dependent Types

Helion supports **dependent function types** where the return type can depend on the value of an argument:

```helion
// Length-indexed vectors
struct Vec<T, n: Nat> {
    data: [T; n],
}

fn head<T, n: Nat>(v: Vec<T, n+1>) -> T {
    // Type-safe: head can only be called on non-empty vectors
    v.data[0]
}

fn append<T, n: Nat, m: Nat>(a: Vec<T, n>, b: Vec<T, m>) -> Vec<T, n+m> {
    // Return type encodes the resulting length
    // Compiler verifies this at compile time
}

// Type-safe matrix multiplication
fn mat_mul<a: Nat, b: Nat, c: Nat>(
    A: Matrix<f32, a, b>,
    B: Matrix<f32, b, c>
) -> Matrix<f32, a, c> {
    // Dimension mismatch is a compile-time error, not runtime
}
```

### 3.4 Refinement Types

Refinement types are **first-class** in Helion, not external annotations:

```helion
// Refined type alias
type Positive = {x: Int | x > 0};
type NonEmpty<T> = {v: Vec<T> | v.len > 0};

// Function with refined types
fn divide(x: Int, y: Positive) -> Int {
    x / y  // Safe: y > 0 guaranteed by type
}

// Refinement subtyping
fn abs(x: Int) -> {y: Int | y >= 0} { ... }

// Arrays with bounded indices
fn safe_access<T, n: Nat>(arr: [T; n], i: {j: UInt | j < n}) -> T {
    arr[i]  // No bounds check needed at runtime!
}

// Gradual refinement: opt-in complexity
fn quick_sort(arr: &mut [Int]) {
    // No refinements needed here — standard code
}

fn verified_sort(arr: &mut [Int])
    requires {arr.is_sorted() on return}
{
    // Refinement specification for verification
}
```

Refinement predicates are automatically discharged by the **SMT solver** (Z3/cvc5) or by **AI-generated proof hints**. The programmer can choose the verification level per module.

### 3.5 Algebraic Effects

Helion uses **evidence-passing** algebraic effects inspired by Koka, with O(1) handler dispatch:

```helion
// Effect declaration
effect IO {
    fn read_line() -> String;
    fn print_line(s: &str);
    fn read_file(path: &str) -> Result<String, IOError>;
}

// Effectful function signature
fn greet_user(name: &str) requires IO {
    perform IO::print_line("Hello, {name}!");
}

// Effect polymorphism
fn map<T, U, E>(xs: Vec<T>, f: fn(T) -> U requires E) -> Vec<U> requires E {
    // Automatically propagates effect E
}

// Handling effects
fn main() {
    let result = handle IO {
        read_line() -> resume("simulated input"),
        print_line(s) -> { println(s); resume(()) },
        read_file(p) -> resume(Ok(std::fs::read_to_string(p))),
    } in {
        greet_user("Helion");
    };
}
```

Effects are **inferred** by default. The programmer only writes effect annotations when they want to document or constrain.

### 3.6 Type Inference

Helion uses **bidirectional type inference** with **first-class polymorphism**:

```helion
// Type inference handles complex cases
fn compose(f: fn(B) -> C, g: fn(A) -> B) -> fn(A) -> C {
    |x| f(g(x))  // Types A, B, C inferred automatically
}

// Higher-rank polymorphism
fn apply<T>(f: fn<X>(X) -> X, x: T) -> T {
    f(x)
}

// Type inference with linear types
fn with_file<T>(path: &str, f: fn(File) -> T) -> T {
    let file = File::open(path);
    let result = f(file);  // file is linear, consumed by f
    result
}
```

### 3.7 Traits and Type Classes

```helion
trait Show {
    fn show(&self) -> String;
}

trait Eq {
    fn eq(&self, other: &Self) -> Bool;
    fn neq(&self, other: &Self) -> Bool { !self.eq(other) }
}

trait Ord: Eq {
    fn cmp(&self, other: &Self) -> Ordering;
}

// Implementation
impl Show for Int {
    fn show(&self) -> String { /* ... */ }
}

// Generic constraint
fn sort<T: Ord>(xs: &mut [T]) { ... }

// Associated types
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

---

## 4. Memory & Ownership

### 4.1 Core Memory Model

Helion uses a **hybrid memory model** that combines the best of multiple approaches:

1. **Compile-time ownership** (like Rust/Mojo) for predictable lifetimes
2. **Generational references** (like Vale) for flexibility without borrow checker complexity
3. **Arena/region allocation** for phase-oriented workloads
4. **Optional GC** for complex cyclic data structures (opt-in)

### 4.2 Borrowed by Default

Inspired by Mojo, Helion uses **borrowed by default** semantics:

```helion
// Arguments are borrowed (&T) by default — no ownership transfer
fn greet(name: str) {  // Actually: fn greet(name: &str)
    println("Hello, {name}");
}  // name is NOT consumed

// Explicit ownership transfer with ^ operator
fn take_name(name: ^str) {  // Takes ownership
    println("I own: {name}");
}  // name is dropped here

// Explicit borrow with &
fn borrow_name(name: &str) {  // Immutable borrow
    println("Borrowed: {name}");
}

// Mutable borrow with &mut
fn modify_name(name: &mut str) {
    name.push_str("!");
}

fn example() {
    let mut n = "Helion";
    greet(n);         // Borrowed — n still valid
    greet(n);         // Borrowed again — still valid
    borrow_name(&n);   // Explicit borrow
    modify_name(&mut n);  // Mutable borrow
    take_name(^n);    // Ownership transferred — n no longer valid
    // greet(n);       // ERROR: n was moved
}
```

### 4.3 Linear Capabilities

Resources are managed via **linear capabilities**:

```helion
// File capability is linear (must be used exactly once)
struct FileCap;

fn open_file(path: &str) -> (FileCap, File) {
    // Returns capability and file handle
}

fn read_file(cap: FileCap, file: &File) -> (FileCap, String) {
    // Consumes cap, returns new cap
}

fn close_file(cap: FileCap, file: File) {
    // Consumes both cap and file
}

fn example() {
    let (cap, file) = open_file("data.txt");
    let (cap, data) = read_file(cap, &file);
    println(data);
    close_file(cap, file);  // Must happen — compiler enforces
}
```

### 4.4 Region and Arena Allocation

```helion
// Region allocation for bulk deallocation
fn process_batch(data: Vec<Record>) {
    region batch_region {
        let mut temp = Vec::new_in(batch_region);
        for record in data {
            temp.push(transform(record));
        }
        // All allocations in temp are freed at once
    }  // batch_region is freed here
}

// Arena allocator for repeated allocations
fn parser_arena() {
    let arena = Arena::new();
    loop {
        let tokens = tokenize(&arena, read_line());
        parse(&arena, tokens);
        arena.reset();  // O(1) reset, reuse memory
    }
}
```

### 4.5 Generational References (Optional)

For cases where borrow checking is too restrictive:

```helion
// Generational references with runtime check (Vale-inspired)
fn cyclic_data() {
    let node = gen_ref Node::new();
    node.next = Some(node.clone_gen());  // Safe shared reference
    // Runtime generation check on access, eliminated statically where possible
}
```

### 4.6 Ghost State and Verification

```helion
// Ghost state for verification (erased at runtime)
fn binary_search(arr: &[Int], target: Int) -> Option<usize>
    requires { arr.is_sorted() }
    ensures { result.is_some() -> arr[result.unwrap()] == target }
{
    // Ghost variable tracking the invariant
    ghost mut invariant: {lo, hi | arr[0..lo] < target && arr[hi..] > target};
    // ... implementation
}
```

---

## 5. AI-Native Integration

### 5.1 The `by` Operator

Helion integrates LLMs as a **language primitive** via the `by` operator (inspired by Jac's MTP):

```helion
// AI-generated function implementation
fn summarize(text: &str) -> String
    by gpt-4

// With typed constraints
fn sort_by_relevance<T: Show>(items: Vec<T>, query: &str) -> Vec<T>
    by claude-3
    requires { result.len() == items.len() }  // Structural guarantee

// AI-assisted type inference
fn complex_transformation(data: Data) -> Result<Processed, Error>
    by llama-3
    verified {  // Generated code is verified against spec
        preconditions { data.is_valid() }
        postconditions { result.is_ok() -> result.unwrap().is_valid() }
    }
```

The compiler generates a **meaning-based intermediate representation (MT-IR)** for AI functions, enabling:
- Semantic verification of generated code
- Type-safe integration with manual code
- Automatic test generation for AI-generated functions

### 5.2 Semantic Code Search

Helion has **built-in semantic code search** across the entire codebase:

```helion
// Search by intent, not keyword
semantic "find functions that parse JSON and handle errors"

// Returns a list of matching functions with similarity scores
// Integrated into the LSP for IDE autocomplete

// Semantic diff
semantic diff {
    "What changed in the networking layer?"
}
```

### 5.3 AI Effect System

AI operations are tracked as **effects** with budgets and approval boundaries:

```helion
effect AI {
    fn generate<T>(spec: &str) -> T;        // Text generation
    fn embed(text: &str) -> Embedding;       // Vector embedding
    fn complete(prompt: &str) -> String;    // Code completion
    fn verify(code: &str) -> Proof;         // Formal verification
}

// AI budget tracking
fn process_documents(docs: Vec<&str>) requires AI::budget(1000) {
    // Each AI operation deducts from budget
    // Budget exceeded = compile-time error or runtime exception
}

// Approval boundaries for safety-critical code
fn medical_diagnosis(symptoms: &[Symptom]) -> Diagnosis
    requires AI::approved(\"medical-review-board\")
    by med-gpt
```

### 5.4 Differentiable Programming

Helion supports **automatic differentiation** as a language primitive:

```helion
// Differentiable function
@differentiable
fn neural_net(x: Tensor<f32>) -> Tensor<f32> {
    let w1 = param(Tensor::random([784, 256]));
    let b1 = param(Tensor::zeros([256]));
    let w2 = param(Tensor::random([256, 10]));
    let b2 = param(Tensor::zeros([10]));

    let h1 = relu(x @ w1 + b1);
    softmax(h1 @ w2 + b2)
}

// Gradient computation
fn train_step(x: Tensor<f32>, y: Tensor<f32>) {
    let loss = cross_entropy(neural_net(x), y);
    let grads = grad(loss, [w1, b1, w2, b2]);
    optimizer.step(grads);
}
```

### 5.5 Neuro-Symbolic Synthesis

Helion's **intent compiler** translates natural language to code via a neuro-symbolic pipeline:

```
Natural Language Intent
    ↓
[Semantic Parser] → Structured Intent Representation (SIR)
    ↓
[Symbolic Solver] → Type constraints, verification conditions
    ↓
[Code Synthesizer] → Candidate programs (neural + symbolic)
    ↓
[Verifier] → Formal proof or counterexample
    ↓
Helion AST (verified)
```

```helion
// Intent declaration
intent "parse a CSV file into a structured record type,
       handling missing fields gracefully"

// The compiler generates:
struct Person {
    name: String,
    age: Option<Int>,
    email: Option<String>,
}

fn parse_csv(path: &str) -> Result<Vec<Person>, ParseError> {
    // Generated by AI, verified by compiler
}
```

---

## 6. Concurrency & Distribution

### 6.1 Actor Model Primitives

Helion unifies **local concurrency** and **distributed computing** through the actor model:

```helion
// Actor definition
actor Database {
    state {
        data: Map<Key, Value>,
    }

    // Message handlers
    handle get(key: Key) -> Option<Value> {
        self.data.get(key)
    }

    handle set(key: Key, value: Value) {
        self.data.insert(key, value);
    }

    handle delete(key: Key) -> Option<Value> {
        self.data.remove(key)
    }
}

// Actor instantiation (local or remote)
let db = spawn Database::new() on node::local;
let remote_db = spawn Database::new() on node::find("db-cluster");

// Location-transparent messaging
let value = await db.get("user:123");  // Local
let value = await remote_db.get("user:123");  // Remote — same syntax!
```

### 6.2 Structured Concurrency

```helion
// Structured concurrency with automatic cancellation
async fn fetch_all(urls: Vec<&str>) -> Vec<Result<String, Error>> {
    concurrent {  // All tasks in this block are scoped
        let handles: Vec<_> = urls.map(|url| spawn fetch(url));
        // If any task fails, all are cancelled
        // If parent is cancelled, all children are cancelled
        await handles
    }
}
```

### 6.3 CRDTs for Distributed State

```helion
// CRDT-typed data structures
struct Counter {
    value: GCounter<Int>,  // Grow-only counter CRDT
}

struct ShoppingCart {
    items: ORSet<Item>,     // Observed-Remove Set CRDT
}

// Automatic merge semantics
fn merge_carts(a: ShoppingCart, b: ShoppingCart) -> ShoppingCart {
    a.items.merge(b.items)  // Mathematically guaranteed convergence
}
```

### 6.4 Automatic Parallelization

```helion
// Parallel map (automatic)
@parallel
fn process_images(images: Vec<Image>) -> Vec<Processed> {
    images.map(|img| transform(img))  // Automatically parallelized
}

// Polyhedral loop optimization
@polyhedral
fn matrix_multiply(A: Matrix, B: Matrix) -> Matrix {
    for i in 0..A.rows {
        for j in 0..B.cols {
            for k in 0..A.cols {
                C[i][j] += A[i][k] * B[k][j];
            }
        }
    }
    // Compiler automatically parallelizes and tiles loops
}
```

### 6.5 Distributed Computing

```helion
// Distributed function annotation
@distributed
fn train_model(data: Dataset) -> Model {
    data.shards().par_map(|shard| {
        shard.train_epoch()
    }).reduce(|a, b| a.merge(b))
}

// Location-aware placement
@place("gpu-cluster")
fn infer(batch: Tensor) -> Tensor { ... }

@place("edge-device")
fn preprocess(image: Image) -> Tensor { ... }
```

---

## 7. Effect System

### 7.1 Built-in Effects

```helion
// Core effects
effect IO { ... }              // Input/output
effect Net { ... }             // Network communication
effect FS { ... }              // File system
effect AI { ... }              // AI/LLM operations
effect Random { ... }          // Random number generation
effect Time { ... }            // Time and timing
effect Console { ... }         // Terminal I/O
effect Log { ... }             // Logging
effect DB { ... }              // Database access
```

### 7.2 Effect Polymorphism

```helion
// Generic over effects
fn map<T, U, E>(xs: Vec<T>, f: fn(T) -> U requires E) -> Vec<U> requires E {
    // Automatically propagates E
}

// Effect constraints
fn pure_computation<T>(x: T) -> T requires () {
    // No effects allowed
}

// Multiple effects
fn log_and_save(data: &Data) requires IO + Net + Log {
    // Can perform IO, network, and logging
}
```

### 7.3 Effect Handlers

```helion
// Mocking with effect handlers
fn test_user_service() {
    let result = handle IO + Net {
        IO::read_file(p) -> resume(Ok("test data".to_string())),
        Net::fetch(url) -> resume(Ok(HttpResponse::ok("{\"status\": \"ok\"}"))),
    } in {
        user_service.process_request();
    };
    assert(result.status == Status::Ok);
}
```

---

## 8. Intent-Driven Programming

### 8.1 Intent Declarations

```helion
// Intent as a first-class construct
intent "Calculate the moving average of a time series
       with a window of 7 days, handling missing data
       by linear interpolation"
fn moving_average(series: TimeSeries) -> TimeSeries
    by claude-3
    verified
```

### 8.2 Intent Layering

Following the IOP methodology:

```helion
// project.intent — Business analyst level
intent "Build a user recommendation system
       that suggests products based on purchase history
       and browsing behavior, respecting privacy preferences"

// module.intent — Architect level
module recommendation_engine {
    intent "Implement collaborative filtering
           with matrix factorization for user-product interactions"
    
    // component.intent — Developer level
    intent "Compute user similarity using cosine similarity
           on normalized purchase vectors"
    fn user_similarity(a: UserProfile, b: UserProfile) -> f64 {
        // Developer writes this explicitly
        // Or AI generates from intent
    }
}
```

### 8.3 Bidirectional Translation

```helion
// Code to intent (reverse engineering)
intent_of fn quicksort(arr: &mut [Int]) {
    "Sort an array in-place using the quicksort algorithm
     with O(n log n) average-case complexity"
}

// Intent to code (forward generation)
intent "Sort an array using merge sort"
fn merge_sort(arr: &mut [Int]) -> impl by ai {
    // Generated by AI, verified by compiler
}
```

---

## 9. Compilation Model

### 9.1 Multi-Level IR

Helion compiles through a **MLIR-inspired multi-level intermediate representation**:

```
Helion Source (.hel)
    ↓ [Parser + Type Checker]
Helion AST (dependent types, effects, refinements)
    ↓ [Desugar + Elaborate]
Core Helion (simplified AST)
    ↓ [Effect Handler Translation]
Effect-Free Core (continuations, closures)
    ↓ [Refinement Erasure]
Linear Core (QTT with multiplicities)
    ↓ [Memory Lowering]
Region Core (allocations made explicit)
    ↓ [AI Optimization Pass]
Optimized Region Core
    ↓ [Code Generation]
MLIR / LLVM IR / WASM / GPU dialect
    ↓ [Backend]
Machine Code / Bytecode / GPU Kernel
```

### 9.2 AI-Driven Optimization

```helion
// Compiler learns from execution profiles
@optimize(profile = "production")
fn hot_path(data: &[f64]) -> f64 {
    // Compiler uses RL to find optimal unroll factor,
    // vectorization strategy, and loop tiling
}

// Profile-guided optimization is continuous
// The compiler recompiles and reoptimizes based on
// runtime telemetry
```

### 9.3 Verified Compilation

```helion
// Verified optimization pass
@verified
fn optimize_loop(loop: Loop) -> Loop {
    // Every optimization is proven correct using Alive2-style
    // translation validation
}
```

### 9.4 Compilation Targets

| Target | Use Case | Backend |
|--------|----------|---------|
| Native (x86_64, ARM64) | Systems, servers | LLVM |
| WebAssembly | Browsers, edge | Wasmtime / WASI |
| GPU (CUDA, ROCm, Metal) | AI/ML training | MLIR GPU dialect |
| TPU / NPU | Inference accelerators | Custom MLIR dialect |
| Embedded (RISC-V, ARM) | IoT, embedded | LLVM + custom passes |

---

## 10. Security Model

### 10.1 Capability-Based Security

Every resource access is gated by a **linear capability**:

```helion
// Capability hierarchy
trait Capability;

struct FileCap implements Capability;
struct NetworkCap implements Capability;
struct AICap implements Capability;
struct MemoryCap implements Capability;

// Function requires capabilities
fn dangerous_operation()
    requires FileCap + NetworkCap + AICap::budget(100)
{
    // Can only be called with these capabilities
}

// Capability attenuation
fn read_only_file(cap: FileCap) -> FileCap::ReadOnly {
    cap.read_only()  // Downgrade capability
}
```

### 10.2 Information Flow Control

```helion
// Security labels
struct Secret<T> { value: T }
struct Public<T> { value: T }

// Declassification
fn declassify<T>(x: Secret<T>, auth: DeclassifyCap) -> Public<T> {
    auth.use(|cap| {  // cap consumed
        Public { value: x.value }
    })
}

// No implicit flow from Secret to Public
fn example(secret: Secret<Int>, public: Public<Int>) -> Public<Int> {
    // ERROR: Cannot return Secret as Public
    // if secret.value > 0 { public } else { secret }
}
```

### 10.3 Memory Safety Guarantees

| Vulnerability | Helion Prevention |
|--------------|-------------------|
| Buffer overflow | Dependent array types + bounds checking |
| Use-after-free | Linear/affine types + ownership |
| Double-free | Linear capabilities |
| Memory leaks | Region allocation + linear drop check |
| Null pointer | Option<T> — no nulls in safe code |
| Data races | Ownership + effect system |
| Use of uninitialized memory | Definite assignment analysis |

### 10.4 Supply Chain Security

```helion
// Automatic SBOM generation
package my_app v1.0.0 {
    sbom = generate_sbom();  // SPDX format
    // Every dependency is tracked with hash and signature
}

// Reproducible builds
@reproducible
fn build() -> Artifact { ... }
```

---

## 11. Standard Library

### 11.1 Core Types

```helion
module std::core;

// Option and Result
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }

// Smart pointers
struct Box<T> { ptr: *mut T }
struct Rc<T> { count: *mut usize, ptr: *mut T }  // Reference counted
struct Arc<T> { count: *mut AtomicUsize, ptr: *mut T }  // Thread-safe RC

// Reference types
struct Ref<'a, T> { ptr: *const T, _marker: PhantomData<&'a T> }
struct RefMut<'a, T> { ptr: *mut T, _marker: PhantomData<&'a mut T> }
```

### 11.2 Collections

```helion
module std::collections;

struct Vec<T> { ... }
struct Map<K: Hash + Eq, V> { ... }
struct Set<T: Hash + Eq> { ... }
struct Queue<T> { ... }
struct Deque<T> { ... }
struct BTreeMap<K: Ord, V> { ... }
struct BTreeSet<T: Ord> { ... }
struct HashMap<K: Hash + Eq, V> { ... }
struct HashSet<T: Hash + Eq> { ... }

// CRDT collections
struct GCounter<T> { ... }  // Grow-only counter
struct PNCounter<T> { ... }  // Increment/decrement counter
struct ORSet<T> { ... }  // Observed-remove set
struct LWWRegister<T> { ... }  // Last-write-wins register
```

### 11.3 I/O

```helion
module std::io;

trait Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IOError>;
}

trait Writer {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IOError>;
    fn flush(&mut self) -> Result<(), IOError>;
}

struct File { ... }
struct TcpStream { ... }
struct Stdin { ... }
struct Stdout { ... }
```

### 11.4 Networking

```helion
module std::net;

struct TcpListener { ... }
struct TcpStream { ... }
struct UdpSocket { ... }
struct HttpClient { ... }
struct HttpServer { ... }

// Actor-based networking
fn listen(addr: &str) -> Actor<Connection> { ... }
```

### 11.5 AI Module

```helion
module std::ai;

// LLM primitives
struct LLM {
    model: ModelId,
    temperature: f32,
    max_tokens: usize,
}

fn generate<T>(llm: &LLM, prompt: &str) -> Result<T, AIGenerationError>;
fn embed(text: &str) -> Embedding;
fn complete(prompt: &str) -> String;

// Semantic search
fn semantic_search<T>(query: &str, corpus: &[T]) -> Vec<Scored<T>>;

// Differentiable programming
fn grad<T>(f: fn(T) -> T, x: T) -> T;
fn forward<T>(f: fn(T) -> T, x: T) -> (T, T);  // Value + gradient
```

---

## 12. Developer Experience

### 12.1 Live Programming

```helion
// Code changes apply without restart
@live
fn ui_component() -> View {
    // Edit this function and see changes immediately
    // State is preserved across reloads
}

// Hot data reloading
@hot_reload("config.json")
static CONFIG: Config;
```

### 12.2 Time-Travel Debugging

```helion
// Recording execution traces
@record
fn critical_algorithm(data: &[Int]) -> Result {
    // Every execution is recorded
}

// Time-travel debugging commands (in debugger)
// rewind 5s          // Go back 5 seconds
// inspect x at 3.2s  // Inspect variable x at time 3.2s
// diff before after  // Compare state before/after function call
```

### 12.3 REPL

```helion
$ helion repl
Helion v0.1.0 REPL
> let x = 42
x: Int = 42
> :type x
Int
> :intent "sort x in descending order"
Generated: fn sort_desc(v: &mut [Int]) { ... }
> :verify sort_desc
✓ Verification successful (0.3s)
> :ai "explain this function"
This function sorts a mutable slice of integers in descending order
using the quicksort algorithm...
```

### 12.4 LSP Features

- **Semantic highlighting** based on QTT multiplicities
- **AI-assisted autocomplete** using semantic search
- **Intent suggestions** — write intent, get code
- **Refinement type hints** — show inferred refinements
- **Effect annotations** — highlight effectful code
- **Capability tracking** — visualize capability flow

---

## 13. Formal Semantics

### 13.1 Core Calculus: Helion Core (λ<sup>QTT</sup>)

Helion Core is a typed lambda calculus with:

- **QTT variables**: Γ ⊢ t : T @ q (where q ∈ {0, 1, ω, affine})
- **Dependent functions**: Π(x : A) . B(x)
- **Refinement types**: {x : A | P(x)}
- **Effect types**: T ! E
- **Linear capabilities**: !<sub>1</sub> Cap

### 13.2 Type Safety Theorem

**Theorem (Progress):** If ⊢ e : T, then either e is a value or there exists e' such that e → e'.

**Theorem (Preservation):** If Γ ⊢ e : T and e → e', then Γ ⊢ e' : T.

**Theorem (Memory Safety):** If a Helion program compiles without `unsafe` blocks, it is free from:
- Use-after-free
- Double-free
- Buffer overflows
- Null pointer dereferences
- Data races

### 13.3 Verification Levels

| Level | What is Verified | Overhead | Use Case |
|-------|-----------------|----------|----------|
| **0 — None** | Type safety only | Minimal | Prototyping |
| **1 — Basic** | Refinements on public APIs | Low | Production |
| **2 — Standard** | All refinements, loop invariants | Medium | Critical systems |
| **3 — Full** | Functional correctness + termination | High | Safety-critical |
| **4 — Certified** | Machine-checkable proof | Very High | Aerospace, medical |

---

## Appendix A: Grammar

```
module ::= 'module' ident ';' decl*

decl ::= fn_decl | struct_decl | enum_decl | trait_decl | impl_decl
       | intent_decl | actor_decl | const_decl | use_decl

fn_decl ::= 'fn' ident generic_params? '(' param* ')' ('->' type)?
            ('requires' effect_list)? fn_body?
            ('by' model)? ('verified' verif_block)?

param ::= ident ':' type ('=' expr)?

type ::= ident | 'fn' '(' type* ')' ('requires' effect_list)? '->' type
       | '&' type | '&mut' type | '^' type | '!' type
       | '{' ident ':' type '|' pred '}'  // refinement
       | '(' type ')' | '[' type ';' expr ']' | '()' | '!'
       | type '!' effect_list  // effect type

expr ::= literal | ident | path | expr '(' expr* ')'
       | 'if' expr '{' expr '}' 'else' '{' expr '}'
       | 'match' expr '{' arm* '}'
       | 'loop' '{' expr* '}' | 'while' expr '{' expr* '}'
       | 'for' ident 'in' expr '{' expr* '}'
       | 'perform' path '::' ident '(' expr* ')'
       | 'handle' effect_list '{' handler* '}' 'in' '{' expr '}'
       | 'async' expr | 'await' expr | 'spawn' expr
       | 'par' '{' expr* '}'
       | 'intent' string fn_decl
       | 'by' model

arm ::= pattern '->' expr

pattern ::= '_' | ident | literal | struct_pattern | enum_pattern

handler ::= ident '(' param* ')' '->' 'resume' '(' expr ')' | expr

intent_decl ::= 'intent' string fn_decl ('by' model)?

effect_list ::= effect ('+' effect)* | '()'

effect ::= ident ('::' ident)?

model ::= 'gpt-4' | 'claude-3' | 'llama-3' | ident

verif_block ::= '{' ('preconditions' pred* 'postconditions' pred*)? '}'
```

---

## Appendix B: Reserved for Future Extensions

- **Visual programming layer** — AST-based visual editor
- **Quantum-classical hybrid** — Quantum algorithm primitives
- **Spatial computing** — 3D data structures and computations
- **Temporal logic** — CTL/LTL for reactive systems
- **Probabilistic programming** — First-class random variables and inference
- **Homomorphic encryption** — Encrypted computation types

---

*This specification is a living document. Research findings are continuously integrated into the design.*
