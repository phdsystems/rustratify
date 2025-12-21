# Fullstack File Processing Web Service

> A comprehensive example demonstrating Rustratify's Stratified Encapsulation Architecture (SEA) pattern in a real-world fullstack application.

## 🎯 Overview

This example showcases how to build a complete fullstack application using **Rustratify's 5-layer SEA pattern**. It features:

- **🦀 Rust Backend**: High-performance REST API built with Axum
- **🎨 Modern Frontend**: Premium web UI with glassmorphism and smooth animations
- **📦 Multiple Providers**: JSON, YAML, CSV, and Markdown file processors
- **🔌 Dynamic Registration**: Runtime provider discovery and management
- **🏗️ Proper SEA Architecture**: Clear layer separation with enforced dependencies

## 🏗️ SEA Architecture

This example demonstrates **proper SEA layering** with separate modules:

```
examples/fullstack_server/
├── main.rs                  # Entry point
├── mod.rs                   # Module structure & layer exports
├── common/                  # L1: Foundation
│   └── mod.rs              # DTOs, shared types
├── spi/                     # L2: Service Provider Interface
│   ├── mod.rs
│   ├── file_processor.rs   # FileProcessor trait
│   ├── json_processor.rs
│   ├── yaml_processor.rs
│   ├── csv_processor.rs
│   └── markdown_processor.rs
├── api/                     # L3: Consumer contracts
│   └── mod.rs              # Public API types
├── core/                    # L4: Implementation (not exported)
│   ├── mod.rs
│   └── app_state.rs        # Registry management
└── facade/                  # L5: Public interface
    ├── mod.rs
    └── handlers.rs         # REST API handlers
```

### Layer Dependencies

```text
L5 (facade)  → L4 (core) → L3 (api) → L1 (common)
                         → L2 (spi) → L1 (common)
```

**Key principle**: Core layer (L4) is NOT exported - only the facade is public.

## 📋 Features

### Backend Components

#### Common Layer (L1): Foundation
- `ProcessingResult`: DTO for file processing results
- `ProcessorInfo`: Provider metadata
- `ApiResponse<T>`: Generic API response wrapper

#### SPI Layer (L2): Provider Implementations
- **JsonProcessor**: Validates and pretty-prints JSON files
- **YamlProcessor**: Parses YAML and converts to JSON
- **CsvProcessor**: Analyzes CSV structure and converts to JSON
- **MarkdownProcessor**: Analyzes markdown content (word count, headers, links)
- **FileProcessor trait**: Extension of `Provider` trait for file processing

#### API Layer (L3): Public Contracts
- Re-exports public types from Common layer
- Provides stable API surface for consumers

#### Core Layer (L4): Business Logic (NOT exported)
- **AppState**: Application state with provider registry
- Registry initialization with all processors
- Thread-safe registry access via `Arc<RwLock<Registry>>`

#### Facade Layer (L5): REST API
- `GET /api/processors` - List all registered processors with supported extensions
- `POST /api/process` - Upload and process files using appropriate provider
- `GET /`, `/style.css`, `/app.js` - Serve the frontend application

### Frontend Features

- **📤 File Upload**: Drag-and-drop and click-to-browse file selection
- **📊 Live Processor List**: Real-time display of registered providers
- **✨ Processing Results**: Beautiful visualization of processing output and metadata
- **🎨 Premium Design**: Modern UI with:
  - Glassmorphism effects
  - Smooth animations and transitions
  - Responsive layout
  - Dark theme with vibrant accents

## 🚀 Quick Start

### Prerequisites

```bash
# Ensure you have Rust installed
rustc --version

# Navigate to the rustratify project directory
cd rustratify
```

### Running the Example

```bash
# Build and run the fullstack server
cargo run --example fullstack_server
```

The server will start on `http://localhost:3000`. Open your browser and navigate to this URL.

### Expected Output

```
🚀 Rustratify Fullstack Example
================================

✓ Initialized provider registry
  Processors: ["json-processor", "yaml-processor", "csv-processor", "markdown-processor"]

✓ Server ready!

🌐 Open your browser to: http://localhost:3000
```

## 📖 Usage Guide

### 1. View Registered Processors

When you open the application, the left panel displays all registered file processors with their supported file extensions.

### 2. Upload a File

**Method 1: Drag & Drop**
- Drag a file (.json, .yaml, .csv, or .md) from your file system
- Drop it onto the upload zone

**Method 2: Click to Browse**
- Click the upload zone
- Select a file from the file picker

### 3. Process the File

- Once a file is selected, its details appear
- Click the "Process File" button
- View the processing results in the right panel

### 4. Sample Files

Create test files to try the processors:

**test.json**
```json
{
  "name": "Rustratify",
  "version": "0.1.0",
  "features": ["providers", "registry", "async"]
}
```

**test.yaml**
```yaml
service:
  name: file-processor
  port: 3000
  processors:
    - json
    - yaml
    - csv
```

**test.csv**
```csv
name,extension,processor
JSON,.json,json-processor
YAML,.yaml,yaml-processor
CSV,.csv,csv-processor
```

**test.md**
```markdown
# Rustratify Example

This is a **sample** markdown file.

## Features
- Provider pattern
- Registry management
- File processing
```

## 🏗️ Architecture

This example demonstrates the SEA pattern with **proper module-based layer separation**:

### Module Structure

The example is organized into separate modules, each representing a distinct SEA layer:

| Layer | Module | Purpose | Exported? |
|-------|--------|---------|-----------|
| L1 | `common/` | DTOs, shared types | ✅ Yes |
| L2 | `spi/` | Provider implementations | ✅ Yes |
| L3 | `api/` | Public contracts | ✅ Yes |
| L4 | `core/` | Business logic, registry | ❌ No (internal only) |
| L5 | `facade/` | REST API handlers | ✅ Yes |

### Dependency Flow

```text
┌─────────────────────────────────────────┐
│  Facade (L5) - facade/                  │
│  └─ handlers.rs (REST endpoints)        │
├─────────────────────────────────────────┤
│  Core (L4) - core/ [INTERNAL]           │
│  └─ app_state.rs (Registry mgmt)        │
├─────────────────────────────────────────┤
│  API (L3) - api/                        │
│  └─ Public contracts                    │
├─────────────────────────────────────────┤
│  SPI (L2) - spi/                        │
│  └─ Providers: JSON, YAML, CSV, MD      │
├─────────────────────────────────────────┤
│  Common (L1) - common/                  │
│  └─ DTOs, error types                   │
└─────────────────────────────────────────┘
```

**Key architectural points:**
1. **Core is hidden**: L4 (core) is NOT exported from the module root
2. **Clean dependencies**: Each layer only depends on layers below it
3. **Single entry point**: Facade (L5) is the only public interface
4. **Type safety**: Rust's module system enforces layer boundaries at compile-time

### Code Organization

```
fullstack_server/
├── main.rs              # Application entry point
├── mod.rs               # Layer exports & module structure  
├── common/
│   └── mod.rs           # ProcessingResult, ProcessorInfo, ApiResponse
├── spi/
│   ├── mod.rs           # FileProcessor trait
│   ├── json_processor.rs
│   ├── yaml_processor.rs
│   ├── csv_processor.rs
│   └── markdown_processor.rs
├── api/
│   └── mod.rs           # Re-exports from common
├── core/
│   ├── mod.rs
│   └── app_state.rs     # Registry + AppState
└── facade/
    ├── mod.rs
    └── handlers.rs      # get_processors, process_file, serve_*
```

## 🔧 Extending the Example

### Adding a New File Processor

1. **Create a new processor struct**:

```rust
#[derive(Debug)]
struct XmlProcessor {
    name: String,
}

impl XmlProcessor {
    fn new() -> Self {
        Self {
            name: "xml-processor".to_string(),
        }
    }

    fn process(&self, content: &str) -> Result<ProcessingResult, String> {
        // Your XML processing logic
        Ok(ProcessingResult {
            processor: self.name.clone(),
            file_type: "XML".to_string(),
            status: "success".to_string(),
            output: content.to_string(),
            metadata: "XML processed".to_string(),
        })
    }
}
```

2. **Implement the Provider trait**:

```rust
impl Provider for XmlProcessor {
    fn name(&self) -> &str {
        &self.name
    }

    fn extensions(&self) -> &[&str] {
        &[".xml"]
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
```

3. **Register in AppState**:

```rust
impl AppState {
    fn new() -> Self {
        let mut registry = Registry::new();
        
        // ... existing processors
        registry.register(Box::new(XmlProcessor::new()));
        
        // ...
    }
}
```

4. **Add to the process_file handler**:

```rust
let result = if let Some(xml_proc) = provider.as_any().downcast_ref::<XmlProcessor>() {
    xml_proc.process(&content)
} else if /* ... existing processors ... */ {
    // ...
}
```

## 🧪 Testing

### Manual Testing

1. Start the server
2. Open browser to `http://localhost:3000`
3. Test each file type:
   - Upload a JSON file → verify pretty-printing
   - Upload a YAML file → verify conversion to JSON
   - Upload a CSV file → verify table parsing
   - Upload a Markdown file → verify statistics

### API Testing with curl

```bash
# Get list of processors
curl http://localhost:3000/api/processors

# Process a file
curl -X POST http://localhost:3000/api/process \
  -F "file=@test.json"
```

## 🎨 Design System

The frontend uses a custom design system with:

- **Color Palette**: Modern HSL-based colors with primary/secondary accents
- **Glassmorphism**: Backdrop filters and transparency
- **Animations**: Smooth transitions, floating elements, pulse effects
- **Typography**: Inter font family for modern readability
- **Responsive**: Mobile-first design with breakpoints

## 📚 Key Concepts Demonstrated

1. **Provider Pattern**: Extensible file processors implementing a common trait
2. **Registry Management**: Dynamic provider registration and lookup
3. **Type Safety**: Rust's type system ensures compile-time correctness
4. **Async Processing**: Tokio async runtime for concurrent operations
5. **REST API Design**: Clean endpoint structure with proper HTTP semantics
6. **Modern Web Development**: Premium UI/UX with contemporary design patterns

## 🤝 Related Examples

- `basic_registry.rs` - Simple provider registration
- `priority_selection.rs` - Provider selection strategies
- `async_streams.rs` - Asynchronous event processing
- `sea_module.rs` - SEA architecture patterns

## 📝 License

MIT License - Same as the parent Rustratify project

---

**Built with ❤️ using Rustratify**

*Demonstrating the power of the Stratified Encapsulation Architecture pattern*
