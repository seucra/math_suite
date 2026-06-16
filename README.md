math_suite/
├── Cargo.toml           (Workspace root)
├── docs/                (Your markdown, references, exercises)
├── engine/              (The core library)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs       (Exposes the modules)
│       ├── matrices.rs
│       └── probability.rs
└── cli/                 (The command line tool)
    ├── Cargo.toml
    └── src/
        └── main.rs
