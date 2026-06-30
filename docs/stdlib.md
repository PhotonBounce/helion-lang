# Helion Standard Library Documentation

> **Version:** v0.1-alpha  
> **Status:** Design Draft  
> **Last Updated:** 2026-06-30

---

## Table of Contents

1. [Introduction](#1-introduction)
2. [Design Philosophy](#2-design-philosophy)
3. [Module Overview](#3-module-overview)
4. [`std::core` — Core Types and Primitives](#4-stdcore)
5. [`std::collections` — Data Structures](#5-stdcollections)
6. [`std::io` — Input/Output](#6-stdio)
7. [`std::net` — Networking](#7-stdnet)
8. [`std::ai` — AI Primitives](#8-stdai)
9. [`std::concurrent` — Concurrency](#9-stdconcurrent)
10. [Safety Invariants](#10-safety-invariants)
11. [Examples](#11-examples)
12. [Future Work](#12-future-work)

---

## 1. Introduction

The Helion standard library is the foundational set of modules available to every Helion program. Unlike traditional standard libraries, Helion's stdlib is deeply integrated with the language's unique features:

- **Borrowed-by-default semantics**: Arguments are borrowed (`&T`) implicitly; ownership transfer (`^T`) is explicit.
- **Linear capabilities**: Resource handles (files, sockets, futures) are linear (1-multiplicity) and must be consumed exactly once.
- **Algebraic effects**: I/O, network, and AI operations declare their effects, enabling mocking, auditing, and capability-based security.
- **Refinement types**: Collections use refinement types to encode invariants (e.g., `NonEmptyVec<T>` guarantees `.len > 0`).
- **Dependent types**: Vectors can be indexed by length (`Vec<T, n>`), enabling compile-time bounds checking.
- **AI as a primitive**: The `std::ai` module provides typed interfaces to LLMs, embeddings, and semantic search.

The stdlib is **self-hosted**: it is written in Helion itself, demonstrating that the language is expressive enough for systems programming.

---

## 2. Design Philosophy

### 2.1 Correctness by Default

Every stdlib API is designed to make the correct path the easiest path:

- **Null safety**: `Option<T>` replaces null pointers. There is no `null` in safe Helion code.
- **Error safety**: `Result<T, E>` replaces exceptions. The `?` operator provides ergonomic error propagation.
- **Memory safety**: Linear types prevent use-after-free, double-free, and leaks.
- **Thread safety**: The ownership system prevents data races at compile time.

### 2.2 Zero-Cost Abstractions

High-level features compile to zero-overhead machine code:

- `Option<T>` and `Result<T, E>` use niche optimization (e.g., `Option<&T>` is the same size as `&T`).
- `Vec<T>` uses a raw pointer + length + capacity — no vtables, no indirection.
- Effects are erased at compile time via evidence-passing translation.
- Refinement types are checked by the SMT solver and erased at runtime.

### 2.3 Composability

All stdlib types are designed to compose:

- Traits (`Show`, `Eq`, `Ord`, `Clone`) are implemented consistently across types.
- Iterators are lazy and can be chained: `vec.iter().map(f).filter(g).collect()`.
- Effects compose: a function requiring `IO + Net` can call functions requiring `IO` and `Net`.
- AI operations compose with standard code: `generate::<Config>(&llm, "...")` returns a typed `Config`.

### 2.4 Distributed by Design

The stdlib does not treat "networking" as a separate concern from "local computing":

- `spawn` can create tasks locally or remotely with the same syntax.
- `ActorHandle<M>` is location-transparent.
- CRDT types (`GCounter`, `ORSet`, `LWWRegister`) are first-class collections.
- Channels work across node boundaries.

---

## 3. Module Overview

| Module | Purpose | Key Types | Effects Used |
|--------|---------|-----------|--------------|
| `std::core` | Core types, traits, enums | `Option`, `Result`, `Ordering`, `PhantomData`, `Show`, `Eq`, `Ord` | `()` (pure) |
| `std::collections` | Data structures | `Vec`, `Map`, `Set`, `Queue`, `Deque`, `GCounter`, `ORSet` | `()` (pure) |
| `std::io` | File and console I/O | `File`, `Stdin`, `Stdout`, `Reader`, `Writer` | `IO`, `FS` |
| `std::net` | Networking | `TcpListener`, `TcpStream`, `UdpSocket`, `HttpClient` | `Net`, `IO` |
| `std::ai` | AI/LLM integration | `LLM`, `Embedding`, `Scored`, `FromLLM` | `AI` |
| `std::concurrent` | Concurrency primitives | `Future`, `Sender`, `Receiver`, `ActorHandle`, `Mutex` | `Concurrent`, `Net` |

---

## 4. `std::core`

### 4.1 Purpose

`std::core` defines the foundational types and traits that all other modules depend on. It is always implicitly imported and has no external dependencies.

### 4.2 Key Types

#### `Option<T>`

Represents an optional value. Used everywhere a value might be absent.

```helion
let x: Option<Int> = Some(42);
let y: Option<Int> = None;

// Pattern matching
match x {
    Some(v) => println("Value: {v}"),
    None => println("No value"),
}

// Functional combinators
let doubled = x.map(|v| v * 2);  // Some(84)
let default = y.unwrap_or(0);     // 0
```

#### `Result<T, E>`

Represents either success (`Ok`) or failure (`Err`). The primary error-handling mechanism.

```helion
fn divide(x: Int, y: Int) -> Result<Int, String> {
    if y == 0 {
        Err("division by zero".to_string())
    } else {
        Ok(x / y)
    }
}

// The ? operator propagates errors
fn compute() -> Result<Int, String> {
    let a = divide(10, 2)?;
    let b = divide(a, 5)?;
    Ok(b)
}
```

#### `Ordering`

The result of a comparison: `Less`, `Equal`, or `Greater`.

```helion
fn compare(a: Int, b: Int) -> Ordering {
    if a < b { Less }
    else if a > b { Greater }
    else { Equal }
}
```

#### `PhantomData<T>`

A zero-sized type used as a type marker. Erased at runtime (0-multiplicity).

```helion
struct RawPtr<T> {
    ptr: *mut u8,
    _marker: PhantomData<T>,  // Tells the compiler this pointer conceptually owns T
}
```

### 4.3 Core Traits

| Trait | Method | Purpose |
|-------|--------|---------|
| `Show` | `fn show(&self) -> String` | Convert to human-readable string |
| `Eq` | `fn eq(&self, other: &Self) -> Bool` | Structural equality |
| `Ord` | `fn cmp(&self, other: &Self) -> Ordering` | Total ordering |
| `Clone` | `fn clone(&self) -> Self` | Explicit deep copy |
| `Copy` | (no methods) | Implicit bitwise copy (implies `Clone`) |
| `Drop` | `fn drop(self)` | Destructor, called on scope exit |
| `Hash` | `fn hash(&self) -> u64` | Compute hash for `Map`/`Set` keys |
| `Default` | `fn default() -> Self` | Construct a default value |

### 4.4 Trait Implementations for Primitives

All primitive types implement the appropriate core traits:

- **Integers** (`Int`, `UInt`, `i8`..`i64`, `u8`..`u64`, `usize`): `Copy`, `Clone`, `Eq`, `Ord`, `Show`, `Hash`, `Default`
- **Floats** (`f32`, `f64`): `Copy`, `Clone`, `Eq`, `Ord`, `Show`, `Default`
- **Bool**: `Copy`, `Clone`, `Eq`, `Ord`, `Show`, `Default`
- **String**: `Clone`, `Eq`, `Show`, `Default` (NOT `Copy` — it owns heap memory)

---

## 5. `std::collections`

### 5.1 Purpose

The collections module provides data structures with Helion's unique features: dependent types for compile-time bounds, CRDTs for distributed computing, and linear iterators for safe resource management.

### 5.2 `Vec<T>`

A dynamically growable array. The most common collection.

```helion
let mut v = Vec::new();
v.push(1);
v.push(2);
v.push(3);

let first: &Int = v.get(0).unwrap();  // Borrowed access
let last: Option<Int> = v.pop();       // Removes and returns last element

// Borrowed slice
let slice: &[Int] = v.as_slice();

// Mutable access
v.get_mut(1).map(|x| *x = 99);
```

**Refinement type:** `NonEmptyVec<T> = {v: Vec<T> | v.len > 0}`

```helion
fn first_nonempty(v: NonEmptyVec<Int>) -> Int {
    v.get(0).unwrap()  // Safe: len > 0 guarantees element exists
}
```

**Safety invariant:** `len <= capacity` always holds.

### 5.3 `Map<K, V>`

A hash map using robin hood hashing for good cache locality.

```helion
let mut map = Map::new();
map.insert("key", 42);
map.insert("other", 99);

let val: Option<&Int> = map.get("key");
let removed: Option<Int> = map.remove("key");

// Iteration
for (key, value) in map.iter() {
    println("{key}: {value}");
}
```

**Key constraint:** `K: Hash + Eq`

### 5.4 `Set<T>`

A hash set based on `Map<T, ()>`.

```helion
let mut s = Set::new();
s.insert(1);
s.insert(2);
s.insert(3);

let has_two: Bool = s.contains(2);  // true

let other = Set::new();
other.insert(2);
other.insert(4);

let intersection = s.intersection(&other);  // {2}
```

### 5.5 `Queue<T>` and `Deque<T>`

FIFO queue and double-ended queue.

```helion
let mut q = Queue::new();
q.enqueue("first");
q.enqueue("second");
let first = q.dequeue();  // Some("first")

let mut dq = Deque::new();
dq.push_front("front");
dq.push_back("back");
let front = dq.pop_front();  // Some("front")
let back = dq.pop_back();    // Some("back")
```

### 5.6 CRDT Types

CRDTs (Conflict-free Replicated Data Types) are designed for Helion's distributed model. They merge correctly without coordination.

#### `GCounter<T>` — Grow-Only Counter

```helion
let mut counter = GCounter::new();
counter.increment("replica-a", 5);
counter.increment("replica-b", 3);

let total = counter.value();  // 8

// Merge with another replica's counter
let other = GCounter::new();
other.increment("replica-a", 10);  // Higher value for replica-a

let merged = counter.merge(&other);
let new_total = merged.value();  // 13 (max of a: 10, b: 3)
```

#### `PNCounter<T>` — Positive/Negative Counter

```helion
let mut counter = PNCounter::new();
counter.increment("replica-a", 5);
counter.decrement("replica-b", 2);
let total = counter.value();  // 3
```

#### `ORSet<T>` — Observed-Remove Set

```helion
let mut set = ORSet::new();
let tag1 = Uuid::new_v4();
let tag2 = Uuid::new_v4();

set.add("apple", tag1);
set.add("banana", tag2);
set.remove("apple");  // Marks tag1 as observed

let has_apple = set.contains("apple");  // false (tag1 was observed)
```

#### `LWWRegister<T>` — Last-Write-Wins Register

```helion
let mut reg = LWWRegister::new("initial", "replica-a");
reg.write("updated");  // Timestamp auto-increments

let value = reg.read();  // "updated"

// Merge with another replica
let other = LWWRegister::new("other-value", "replica-b");
other.write("newer-value");  // Higher timestamp

let merged = reg.merge(&other);  // "newer-value" wins
```

### 5.7 Iterators

Collections provide linear (consuming) and borrowed (non-consuming) iterators.

```helion
// Linear iteration (consumes the Vec)
for item in vec.into_iter() {
    // item is owned (moved out)
}

// Borrowed iteration (does not consume)
for item in vec.iter() {
    // item is &T (borrowed)
}
```

---

## 6. `std::io`

### 6.1 Purpose

The I/O module provides file and console operations, built on the effect system and linear capabilities. All I/O operations declare the `IO` effect (and `FS` for file system operations).

### 6.2 Core Traits

#### `Reader`

```helion
pub trait Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, IOError> requires IO;
    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> Result<usize, IOError> requires IO;
    fn read_to_string(&mut self, buf: &mut String) -> Result<usize, IOError> requires IO;
    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), IOError> requires IO;
}
```

#### `Writer`

```helion
pub trait Writer {
    fn write(&mut self, buf: &[u8]) -> Result<usize, IOError> requires IO;
    fn flush(&mut self) -> Result<(), IOError> requires IO;
    fn write_all(&mut self, buf: &[u8]) -> Result<(), IOError> requires IO;
    fn write_fmt(&mut self, fmt: &str) -> Result<(), IOError> requires IO;
}
```

### 6.3 `File` — Linear File Handle

A `File` is a **linear resource**: it must be closed exactly once. The compiler enforces this.

```helion
fn read_config(path: &str) -> Result<String, IOError> requires IO + FS {
    let mut file = File::open(path)?;  // Open returns a File
    let mut content = String::new();
    file.read_to_string(&mut content)?;  // Read via Reader trait
    file.close()?;                       // Must be called — compiler enforces
    Ok(content)
}

// File is auto-closed on drop if not explicitly closed
fn process_file(path: &str) -> Result<String, IOError> requires IO + FS {
    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    // file is dropped here, auto-closing the underlying fd
    Ok(content)
}
```

**File modes:** `Read`, `Write`, `Append`, `ReadWrite`

```helion
let mut file = File::create("output.txt")?;
file.write_all("Hello, file!".as_bytes())?;
file.close()?;
```

### 6.4 `Stdin`, `Stdout`, `Stderr`

Standard streams are global handles (zero-sized, `Copy`). They do not need to be closed.

```helion
fn main() requires IO {
    let stdin = Stdin::new();
    let stdout = Stdout::new();

    let mut line = String::new();
    stdin.read_line(&mut line)?;
    stdout.write_line("You said: {line}")?;
}
```

### 6.5 Convenience Functions

```helion
// Read entire file to string
let content = read_to_string("config.json")?;

// Write string to file (creates or truncates)
write_string("output.txt", "Hello, world!")?;

// Append to file
append_string("log.txt", "New entry\n")?;

// Copy file
let bytes_copied = copy_file("src.txt", "dst.txt")?;

// Check if path exists
let exists = path_exists("data.csv");  // true or false
```

### 6.6 Effect Mocking in Tests

Because I/O operations are effectful, they can be mocked in tests using effect handlers:

```helion
fn test_read_config() {
    let result = handle IO + FS {
        IO::read_file(p) -> resume(Ok("test data".to_string())),
        FS::open(p) -> resume(Ok(File::mock())),
    } in {
        read_config("test.conf")
    };
    assert(result == Ok("test data".to_string()));
}
```

---

## 7. `std::net`

### 7.1 Purpose

The networking module provides TCP/UDP primitives and high-level HTTP client/server functionality. All network operations declare the `Net` effect. Connection handles are linear resources.

### 7.2 `TcpListener` and `TcpStream`

```helion
// Echo server
fn echo_server(addr: &str) -> Result<(), NetError> requires Net + IO {
    let listener = TcpListener::bind(addr)?;
    println("Listening on {addr}");

    loop {
        let (mut stream, peer_addr) = listener.accept()?;
        println("Connection from {peer_addr.show()}");

        spawn {
            let mut buf = [0u8; 1024];
            loop {
                match stream.read(&mut buf) {
                    Ok(0) => break,  // Client disconnected
                    Ok(n) => {
                        stream.write_all(&buf[0..n])?;
                        stream.flush()?;
                    }
                    Err(_) => break,
                }
            }
            stream.shutdown(Shutdown::Both)?;
        };
    }
}
```

```helion
// HTTP client using raw TCP
fn fetch_page(host: &str, port: u16) -> Result<String, NetError> requires Net + IO {
    let mut stream = TcpStream::connect("{host}:{port}")?;
    let request = "GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n";
    stream.write_all(request.as_bytes())?;

    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    stream.close()?;
    Ok(response)
}
```

### 7.3 `UdpSocket`

```helion
fn udp_echo_server(addr: &str) -> Result<(), NetError> requires Net + IO {
    let socket = UdpSocket::bind(addr)?;
    let mut buf = [0u8; 1024];

    loop {
        let (n, src) = socket.recv_from(&mut buf)?;
        socket.send_to(&buf[0..n], src)?;
    }
}
```

### 7.4 `HttpClient`

A high-level HTTP client with connection pooling and automatic redirects.

```helion
let client = HttpClient::new()
    .with_timeout(Duration::from_secs(30));

let resp = client.get("https://api.example.com/data")?;
if resp.is_success() {
    let body = resp.body_as_string()?;
    println("{body}");
}

// POST with a body
let resp = client.post("https://api.example.com/submit", b"{\"key\":\"value\"}")?;
```

### 7.5 Actor-Based Networking

Helion's actor model extends to networking. Actors can be spawned remotely:

```helion
actor ChatServer {
    state {
        clients: ORSet<ActorId>,
        messages: Vec<String>,
    }

    handle join(client: ActorId) {
        self.clients.add(client, Uuid::new_v4());
    }

    handle broadcast(msg: String) {
        for client in self.clients.elements() {
            send(client, msg.clone());
        }
        self.messages.push(msg);
    }
}

let server = spawn ChatServer::new() on node::local;
let remote_server = spawn ChatServer::new() on node::find("chat-cluster");

// Location-transparent messaging
server.send(join(my_id));
remote_server.send(broadcast("Hello from remote!"));
```

---

## 8. `std::ai`

### 8.1 Purpose

The AI module is one of Helion's defining features. It provides typed, safe, and budgeted interfaces to large language models. AI is not an external tool — it is a first-class language primitive.

### 8.2 `LLM` Configuration

```helion
let llm = LLM::new("claude-3")
    .with_temperature(0.7)
    .with_max_tokens(4096)
    .with_seed(42)
    .with_system_prompt("You are a helpful coding assistant.");
```

**Model IDs:** `GPT4`, `GPT4Turbo`, `Claude3`, `Claude3Sonnet`, `Claude3Opus`, `Llama3`, `Llama3_70B`, `Custom(String)`

**Temperature:** 0.0 = deterministic, 1.0+ = more creative. Use low temperature for structured outputs.

### 8.3 `generate<T>` — Typed Generation

The `generate` function is the heart of Helion's AI integration. It returns a typed `Result<T, AIGenerationError>`, not raw text.

```helion
// Generate a structured type
struct Sentiment {
    label: String,      // "positive", "negative", "neutral"
    confidence: f32,    // 0.0 to 1.0
}

fn analyze_sentiment(text: &str) -> Result<Sentiment, AIGenerationError> requires AI {
    let llm = LLM::new("claude-3").with_temperature(0.2);
    generate(&llm, "Classify the sentiment of this text: {text}")
}

// Generate a configuration
struct ServerConfig {
    host: String,
    port: u16,
    workers: usize,
}

let config: ServerConfig = generate(&llm, "Generate a config for a web server with 8 workers")?;
```

The compiler:
1. Extracts the type schema for `T`
2. Sends the prompt + schema to the LLM
3. Parses the LLM output into `T`
4. Returns `Ok(T)` on success, `Err(ParseError)` on failure

### 8.4 `embed` — Text Embeddings

```helion
let v1 = embed("The cat sat on the mat");
let v2 = embed("A feline rested on the rug");
let similarity = cosine_similarity(&v1, &v2);  // ~0.9 (high similarity)

let v3 = embed("The stock market crashed today");
let similarity2 = cosine_similarity(&v1, &v3);   // ~0.1 (low similarity)
```

### 8.5 `semantic_search` — Semantic Search

```helion
struct Document {
    title: String,
    content: String,
}

let docs = Vec::new();
docs.push(Document { title: "Rust Guide", content: "Rust is a systems programming language..." });
docs.push(Document { title: "Python Guide", content: "Python is a high-level language..." });
docs.push(Document { title: "Memory Safety", content: "Memory safety prevents vulnerabilities..." });

let results = semantic_search("systems programming", &docs);
for scored in results {
    println("{scored.score:.2}: {scored.item.title}");
}
// Output:
// 0.92: Rust Guide
// 0.85: Memory Safety
// 0.45: Python Guide
```

### 8.6 `complete` — Code Completion

```helion
let context = "fn factorial(n: Int) -> Int {\n    if n <= 1 {";
let completion = complete(&context);
// completion: "        1\n    } else {\n        n * factorial(n - 1)\n    }\n}"
```

### 8.7 AI Budget Tracking

AI operations consume tokens from a budget. Budgets are tracked at compile time and runtime.

```helion
// This function can use at most 10,000 AI tokens
fn process_documents(docs: Vec<&str>) requires AI::budget(10000) {
    let llm = LLM::new("claude-3");
    for doc in docs {
        let summary: String = generate(&llm, "Summarize: {doc}").unwrap();
        println("{summary}");
    }
}

// Query budget usage
let used = ai_budget_used();
let remaining = ai_budget_remaining();
println("AI budget: {used}/{remaining} tokens used");
```

### 8.8 Verified AI Generation

For safety-critical code, AI generation can be wrapped in verification:

```helion
fn verified_sort(arr: &mut [Int]) requires AI {
    let code = generate_code("sort this array in ascending order");
    verify(code) {
        preconditions { arr.len() > 0 }
        postconditions { arr.is_sorted() }
    }
}
```

### 8.9 `FromLLM` Trait

Types that can be parsed from LLM output implement `FromLLM`:

| Type | Parsing Strategy |
|------|-----------------|
| `String` | Direct return (no parsing) |
| `Int` | Parse as integer, trim whitespace |
| `f32` | Parse as float, trim whitespace |
| `Bool` | Parse "true"/"yes"/"1" or "false"/"no"/"0" |
| `Option<T>` | Check for "none"/"null" first, then parse `T` |
| `Vec<T>` | Split by newlines, parse each as `T` |

The `FromLLM` trait can be automatically implemented for structs using the compiler's auto-derive mechanism.

---

## 9. `std::concurrent`

### 9.1 Purpose

The concurrency module provides structured concurrency primitives: tasks, futures, channels, actors, and synchronization primitives. All concurrency operations declare the `Concurrent` effect.

### 9.2 `Future<T>` — Async Results

A `Future` is a linear resource representing an async computation. It must be awaited exactly once.

```helion
let future = spawn { compute_expensive(data) };
// ... do other work ...
let result = future.await();  // Blocks until done
```

**Important:** Forgetting to await a future is a compile-time error.

```helion
// Map a future without blocking the current task
let future = spawn fetch_data(url);
let processed = future.map(|data| parse_json(data));
let result = processed.await();
```

### 9.3 `spawn` — Task Creation

```helion
// Spawn a task locally
let f1 = spawn { compute_part_a(data_a) };
let f2 = spawn { compute_part_b(data_b) };
let result_a = f1.await();
let result_b = f2.await();

// Spawn on a remote node (distributed)
let remote = spawn_on(node::find("gpu-cluster"), { train_model_shard(data) });
let model = remote.await();
```

### 9.4 `par` — Parallel Execution

```helion
// Execute multiple tasks in parallel
let results = par([
    || process_image(img1),
    || process_image(img2),
    || process_image(img3),
]);

// Parallel map
let processed = par_map(images, |img| transform(img));

// Parallel filter
let filtered = par_filter(users, |u| u.is_active);

// Parallel reduce
let sum = par_reduce(numbers, |a, b| a + b);
```

### 9.5 Channels

Channels are the primary safe communication mechanism between tasks. They are MPMC by default.

```helion
// Unbounded channel
let (tx, rx) = channel::<Int>();

spawn {
    tx.send(42);
    tx.send(99);
    tx.close();
};

let (_, val1) = rx.recv();  // Some(42)
let (_, val2) = rx.recv();  // Some(99)
let (_, val3) = rx.recv();  // None (sender closed, channel empty)
rx.close();
```

```helion
// Bounded channel (capacity 10)
let (tx, rx) = bounded_channel::<String>(10);

// try_send returns the value back if channel is full
match tx.try_send("urgent message") {
    Ok(tx) => { /* sent successfully */ },
    Err((tx, msg)) => { /* channel full, msg returned */ },
}
```

### 9.6 Actors

Actors encapsulate state and process messages serially. They are location-transparent.

```helion
actor Counter {
    state { count: Int }

    handle increment(n: Int) {
        self.count += n;
    }

    handle get() -> Int {
        self.count
    }
}

// Spawn locally
let counter = spawn Counter::new(0);

// Send a message (fire-and-forget)
send(&counter, increment(5));

// Ask and await a response
let value = await ask(&counter, get());
println("Count: {value}");  // 5

// Spawn on a remote node
let remote_counter = spawn Counter::new(0) on node::find("cluster-1");
```

### 9.7 Select and Join

```helion
let f1 = spawn fetch_url("a.com");
let f2 = spawn fetch_url("b.com");

// Wait for the first to finish
match select(f1, f2) {
    Ok((result_a, pending_b)) => {
        println("a.com finished first: {result_a}");
        let result_b = pending_b.await();
    }
    Err((pending_a, result_b)) => {
        println("b.com finished first: {result_b}");
        let result_a = pending_a.await();
    }
}

// Wait for all to finish
let (result_a, result_b) = join(f1, f2);

// Join a vector of futures
let futures: Vec<Future<String>> = urls.map(|url| spawn fetch_url(url));
let results = join_vec(futures);
```

### 9.8 `Mutex<T>` and `RwLock<T>`

For rare cases where shared mutable state is needed:

```helion
let mutex = Mutex::new(0);

// Lock returns a guard that unlocks on drop
{
    let mut guard = mutex.lock();
    *guard.get_mut() += 1;
}  // guard dropped, mutex unlocked here

// RwLock for read-heavy workloads
let lock = RwLock::new(data);
{
    let guard = lock.read();  // Multiple readers allowed
    let value = guard.get();
}
{
    let mut guard = lock.write();  // Exclusive access
    guard.get_mut().modify();
}
```

**Note:** Prefer message passing over shared mutable state. Mutexes are for performance-critical code only.

### 9.9 Structured Concurrency

Tasks are scoped: if a parent task is cancelled, all children are automatically cancelled.

```helion
async fn fetch_all(urls: Vec<&str>) -> Vec<Result<String, Error>> {
    concurrent {  // All tasks in this block are scoped
        let handles: Vec<_> = urls.map(|url| spawn fetch(url));
        // If any task fails, all are cancelled
        // If parent is cancelled, all children are cancelled
        await handles
    }
}
```

---

## 10. Safety Invariants

### 10.1 Memory Safety

| Vulnerability | Prevention Mechanism |
|---------------|---------------------|
| Buffer overflow | Dependent array types + bounds checking in `Vec::get` |
| Use-after-free | Linear types (`File`, `TcpStream`, `Future`) must be consumed exactly once |
| Double-free | Linear capabilities — `close` consumes the handle |
| Memory leaks | `Drop` trait + region allocation; linear drop check at compile time |
| Null pointer | `Option<T>` — no nulls in safe code |
| Data races | Ownership + effect system; `Mutex` and `RwLock` guard types |
| Uninitialized memory | Definite assignment analysis |

### 10.2 Resource Safety

| Resource | Type | Consumption |
|----------|------|-------------|
| `File` | Linear | Must call `close()` or let it drop (auto-close) |
| `TcpStream` | Linear | Must call `shutdown()` or `close()` |
| `TcpListener` | Linear | Must call `close()` |
| `UdpSocket` | Linear | Must call `close()` |
| `Future<T>` | Linear | Must call `await()` (or `try_await()`) |
| `Sender<T>` | Linear | Must call `send()` or `close()` |
| `Receiver<T>` | Linear | Must call `recv()` or `close()` |
| `Stdin` / `Stdout` / `Stderr` | `Copy` | Never need to close |

### 10.3 Effect Safety

Functions that perform effects must declare them. This prevents:

- Accidental I/O in pure functions
- Untracked AI usage in production
- Network access in untrusted code

```helion
fn pure_computation(x: Int) -> Int requires () {
    // No effects allowed here
    x * x
}

fn effectful_function() requires IO + Net + AI {
    // Can perform IO, network, and AI operations
}
```

---

## 11. Examples

### 11.1 Hello World

```helion
module hello;

import std::io;

fn main() requires IO {
    let stdout = Stdout::new();
    stdout.write_line("Hello, Helion!");
}
```

### 11.2 File Processing Pipeline

```helion
module file_processor;

import std::io;
import std::collections;

fn process_log_file(path: &str) -> Result<Vec<String>, IOError> requires IO + FS {
    let content = read_to_string(path)?;
    let lines = content.lines().collect::<Vec<&str>>();

    let mut errors = Vec::new();
    for line in lines {
        if line.contains("ERROR") {
            errors.push(line.to_string());
        }
    }

    Ok(errors)
}
```

### 11.3 AI-Powered Sentiment Analysis

```helion
module sentiment_analysis;

import std::ai;
import std::collections;

struct Sentiment {
    label: String,
    confidence: f32,
}

fn analyze_reviews(reviews: Vec<&str>) -> Vec<Scored<Sentiment>> requires AI {
    let llm = LLM::new("claude-3").with_temperature(0.1);
    let mut results = Vec::new();

    for review in reviews {
        let sentiment: Sentiment = generate(&llm, "Classify sentiment: {review}").unwrap();
        results.push(sentiment);
    }

    results
}
```

### 11.4 Distributed Counter with CRDTs

```helion
module distributed_counter;

import std::collections;
import std::concurrent;

actor DistributedCounter {
    state {
        counter: GCounter<Int>,
    }

    handle increment(amount: Int) {
        self.counter.increment("this-replica", amount);
    }

    handle value() -> Int {
        self.counter.value()
    }

    handle merge(other: GCounter<Int>) {
        self.counter = self.counter.merge(&other);
    }
}

fn main() requires Concurrent + Net {
    let local = spawn DistributedCounter::new();
    let remote = spawn DistributedCounter::new() on node::find("cluster-1");

    send(&local, increment(5));
    send(&remote, increment(3));

    // Merge state from remote
    let remote_value = await ask(&remote, value());
    send(&local, merge(remote_value));

    let total = await ask(&local, value());
    println("Total: {total}");  // 8
}
```

### 11.5 Concurrent Web Crawler

```helion
module web_crawler;

import std::net;
import std::concurrent;
import std::collections;

fn crawl(urls: Vec<&str>) -> Vec<Result<String, NetError>> requires Net + IO + Concurrent {
    concurrent {
        let futures: Vec<Future<Result<String, NetError>>> = urls.map(|url| {
            spawn fetch_page(url)
        });
        join_vec(futures)
    }
}

fn fetch_page(url: &str) -> Result<String, NetError> requires Net + IO {
    let client = HttpClient::new();
    let resp = client.get(url)?;
    if resp.is_success() {
        resp.body_as_string().map_err(|e| NetError::Other(e.show()))
    } else {
        Err(NetError::Other("HTTP {resp.status.show()}".to_string()))
    }
}
```

### 11.6 Semantic Document Search

```helion
module doc_search;

import std::ai;
import std::collections;

struct Document {
    title: String,
    content: String,
}

fn search_documents(query: &str, docs: Vec<Document>) -> Vec<Scored<Document>> requires AI {
    semantic_search_top_k(query, &docs, 5)
}

fn main() requires AI + IO {
    let docs = Vec::new();
    docs.push(Document { title: "Rust Memory Safety", content: "Rust prevents memory errors..." });
    docs.push(Document { title: "Python Data Science", content: "Python is popular for data analysis..." });
    docs.push(Document { title: "Systems Programming", content: "Systems programming requires..." });

    let results = search_documents("memory safety in systems", docs);
    for scored in results {
        println("{scored.score:.2}: {scored.item.title}");
    }
}
```

---

## 12. Future Work

The following features are planned for future iterations of the standard library:

### 12.1 Additional Collections

- `BTreeMap<K: Ord, V>` and `BTreeSet<T: Ord>` — Ordered collections
- `LinkedList<T>` — Efficient insertion/removal at arbitrary positions
- `HashMap<K, V>` and `HashSet<T>` — Alternative hash table implementations
- `PriorityQueue<T: Ord>` — Heap-based priority queue
- `Trie<K, V>` — Prefix-tree for string keys

### 12.2 Additional I/O

- `BufferedReader` / `BufferedWriter` — Buffered I/O for performance
- `MemoryStream` — In-memory stream for testing
- `Path` and `PathBuf` — Cross-platform path manipulation
- `Directory` — Directory traversal and manipulation
- `AsyncFile` — Non-blocking file I/O

### 12.3 Additional Networking

- `HttpServer` — High-level HTTP server with routing
- `WebSocket` — WebSocket client/server
- `TLSStream` — TLS-encrypted TCP connections
- `DNSResolver` — Async DNS resolution
- `gRPC` — gRPC client/server support

### 12.4 Additional AI Features

- `FineTunedModel` — Fine-tuned model management
- `RAG` — Retrieval-Augmented Generation pipeline
- `Agent` — Autonomous agent with tool use
- `ImageGen` — Text-to-image generation
- `SpeechToText` / `TextToSpeech` — Audio AI

### 12.5 Additional Concurrency

- `Semaphore` — Counting semaphore
- `Barrier` — Cyclic barrier for synchronization
- `ThreadPool` — Fixed-size thread pool
- `WorkStealingQueue` — Work-stealing deque for task scheduling
- `DistributedChannel` — Cross-node channels

### 12.6 New Modules

- `std::crypto` — Cryptographic primitives (hashes, ciphers, signatures)
- `std::json` — JSON parsing and serialization
- `std::xml` — XML parsing and serialization
- `std::datetime` — Date and time types and operations
- `std::regex` — Regular expression matching
- `std::test` — Testing framework (assertions, mocking, benchmarking)
- `std::fmt` — String formatting and interpolation
- `std::process` — Process spawning and management
- `std::thread` — Low-level thread primitives
- `std::ffi` — Foreign Function Interface
- `std::simd` — SIMD vector operations

---

*The Helion standard library is a living document. As the language evolves, the stdlib will evolve with it, incorporating new research findings and community feedback.*
