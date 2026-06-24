## Purpose

Literally just screwing around with ideas that have been floating around in my head.

You should not use this language. I'm just having fun and making my own bespoke scripting language.


## Goals/constraints/features

- Declaration is not order-dependant (functions and types can be used earlier in the file than they are defined)
- Strongly typed
- Rusty syntax (curly brackets, semicolons separate statements, turbofish, `fn foo(...) -> ReturnType { ... }`))
- Supports ALL Rust primitive types
- Supports structs, not just dynamic types
- Supports tuples
- Supports anonymous structs with named fields, and/or named function parameters
- All functions can be used as methods with dot notation by making the first argument definitionally the receiver
  - This also supplants "piping" from shell scripting languages. Use chained methods instead.
- Supports destructuring and match statements
- Speed - Code can run as soon as it is parsed, unless waiting on symbols defined later
  - Don't parse entire script into bytecode before running
  - Save code that can be re-run (like loops), but run it as it is parsed the first time as well
- First-class functions
- Operator overloading
  - Index operator can return arbitrary types
- "RAII" (destructors)
  - Maybe optional GC like `mun`, but not the default. It's basically a keyword for `Arc<T>` anyway.
- Rust-like syntax
- Linear Algebra operators and types built-in and overloadable
  - Swizzling
- Robust math library built-in
- Comments
  - /* Multi-line comments are /* nestable */ */
  - // Single line comment is terminated by newline or end of file (EOF)
  - /// Single-line doc comments
  - //* Multi-line doc comments *//
- Macros/attributes?
  - Don't really like rust's `#[...]` syntax, but I'm used to them now and don't know what I'd like better yet
  - `macro_rules` macros are ugly and difficult to reason about and debug
  - Proc macros definitely shouldn't need a separate "crate." Maybe all code is runnable at "compile" time like Jai? Or something similar to Zig's `comptime`? (actually will be interpreted, so "compile time" here really means code can generate other code that gets fed to the interpreter as it is running)
- Enum variants are also separate types (no need to create separate struct to wrap) -- Like the best of both Kotlin and Rust
- Format strings everywhere, no macro needed (maybe syntax like `$"foo{bar}baz"` or something)
- Unicode identifiers (including emoji)

## Architecture & Execution Model

### Concurrent Pipeline
The language uses a pipelined architecture where a **Producer thread** (Lexer/Parser) streams parsed instructions via channels (crossbeam or tokio) to an **Executor thread**. This allows execution to begin almost immediately after parsing starts.

### Dataflow DAG Engine
Instead of linear instruction processing, the parser builds a **Directed Acyclic Graph (DAG)** of tasks. 
- Each node is a computation with specific input dependencies.
- Side effects are preserved using implicit sequence dependencies.
- Independent computations can be executed out-of-order by a work-stealing scheduler (e.g., `Rayon`).

### Reactive Symbol Table
To support order-independent declarations, the runtime uses a **Reactive Symbol Table**. 
- If the Executor encounters an undefined symbol that is currently being parsed, it enters a "wait" state for that specific symbol.
- Once the Parser thread defines the symbol, it signals the table, unblocking any waiting execution tasks.
