# SWE TestGen - Branding Guide

## Brand Identity

### Name

**SWE TestGen**

- Product name: `SWE TestGen`
- Package name: `swe-testgen`
- CSS class prefix: `testgen-`
- Variable prefix: `TESTGEN_`

### Tagline

> "From code to coverage, automatically"

### Positioning

SWE TestGen is a **subtle sub-brand of SWE Studio**, positioned as an integrated capability rather than a standalone product. It inherits SWE Studio's visual language while having its own identity within the QA module.

**Positioning Statement:**

> SWE TestGen is the AI-powered test generation engine built into SWE Studio. It analyzes code structure through advanced AST parsing and automatically generates comprehensive, framework-specific tests to help developers ship with confidence.

---

## Visual Identity

### Logo Mark

**Primary Icon: Code Brackets + Checkmark**

```
Standard (32x32):
┌────────────────┐
│                │
│   {  ✓  }      │
│                │
└────────────────┘

Compact (16x16):
┌────────┐
│ {✓}    │
└────────┘
```

**SVG Implementation:**

```svg
<svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
  <!-- Left bracket -->
  <path d="M8 4L4 12L8 20" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
  <!-- Right bracket -->
  <path d="M16 4L20 12L16 20" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
  <!-- Checkmark -->
  <path d="M9 12L11 14L15 10" stroke="#10b981" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
```

**React Component:**

```tsx
export const TestGenIcon = ({ size = 24, className = "" }) => (
  <svg
    viewBox="0 0 24 24"
    width={size}
    height={size}
    fill="none"
    className={className}
  >
    <path
      d="M8 4L4 12L8 20"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
    <path
      d="M16 4L20 12L16 20"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
    <path
      d="M9 12L11 14L15 10"
      stroke="#10b981"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
  </svg>
);
```

### Logo Lockup

**Horizontal (Primary):**

```
┌──────────────────────────────────────────────────┐
│                                                  │
│  {✓}  SWE TestGen                                │
│       From code to coverage, automatically       │
│                                                  │
└──────────────────────────────────────────────────┘
```

**Compact (Header/Navigation):**

```
┌─────────────────────────┐
│  {✓} SWE TestGen        │
└─────────────────────────┘
```

**Icon Only (Tab/Favicon):**

```
┌────┐
│{✓} │
└────┘
```

### Color Palette

**Primary Colors:**

| Color | Hex | RGB | Usage |
|-------|-----|-----|-------|
| TestGen Green | `#10b981` | `16, 185, 129` | Checkmark, success states, primary accent |
| Studio Blue | `#3b82f6` | `59, 130, 246` | Links, interactive elements (inherited) |
| AI Purple | `#8b5cf6` | `139, 92, 246` | AI-generated indicators |

**Neutral Colors (inherited from SWE Studio):**

| Color | Hex | Usage |
|-------|-----|-------|
| Sidebar Dark | `#1e293b` | Dark backgrounds |
| Surface | `#334155` | Cards, panels |
| Border | `#475569` | Dividers, borders |
| Text Primary | `#e2e8f0` | Primary text (dark mode) |
| Text Muted | `#94a3b8` | Secondary text |

**Semantic Colors:**

| State | Color | Hex |
|-------|-------|-----|
| Success | Green | `#10b981` |
| Warning | Amber | `#f59e0b` |
| Error | Red | `#ef4444` |
| Info | Blue | `#3b82f6` |

**CSS Variables:**

```css
:root {
  /* TestGen specific */
  --testgen-primary: #10b981;
  --testgen-primary-light: #34d399;
  --testgen-primary-dark: #059669;
  --testgen-ai-accent: #8b5cf6;

  /* Inherited from SWE Studio */
  --studio-primary: #3b82f6;
  --studio-sidebar-bg: #1e293b;
  --studio-surface: #334155;
}
```

### Typography

**Inherited from SWE Studio:**

- **Headings:** Inter (system fallback: -apple-system, BlinkMacSystemFont, Segoe UI)
- **Body:** Inter
- **Code:** JetBrains Mono, Fira Code, monospace

**Specific Usage:**

```css
.testgen-title {
  font-family: 'Inter', system-ui, sans-serif;
  font-weight: 600;
  font-size: 1.25rem;
  color: var(--studio-text-primary);
}

.testgen-tagline {
  font-family: 'Inter', system-ui, sans-serif;
  font-weight: 400;
  font-size: 0.875rem;
  color: var(--studio-text-muted);
  font-style: italic;
}

.testgen-code {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 0.875rem;
}
```

---

## UI Components

### Header Bar

```
┌────────────────────────────────────────────────────────────┐
│ {✓} SWE TestGen                              [?] [Settings]│
├────────────────────────────────────────────────────────────┤
│ From code to coverage, automatically                       │
└────────────────────────────────────────────────────────────┘
```

### Generation Card

```
┌────────────────────────────────────────────────────────────┐
│ {✓} Test Generation Complete                               │
├────────────────────────────────────────────────────────────┤
│                                                            │
│  File:      src/utils/parser.ts                            │
│  Tests:     12 generated                                   │
│  Coverage:  ████████████░░░░ 87%  (target: 80%) ✓          │
│  Time:      1.24s                                          │
│                                                            │
│  [View Tests]  [Copy All]  [Export]                        │
│                                                            │
└────────────────────────────────────────────────────────────┘
```

### Test Badge

```tsx
// Unit test badge
<span className="testgen-badge testgen-badge-unit">Unit</span>

// Integration test badge
<span className="testgen-badge testgen-badge-integration">Integration</span>

// E2E test badge
<span className="testgen-badge testgen-badge-e2e">E2E</span>
```

**Badge Styles:**

```css
.testgen-badge {
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 0.75rem;
  font-weight: 500;
  text-transform: uppercase;
}

.testgen-badge-unit {
  background: rgba(16, 185, 129, 0.15);
  color: #10b981;
}

.testgen-badge-integration {
  background: rgba(59, 130, 246, 0.15);
  color: #3b82f6;
}

.testgen-badge-e2e {
  background: rgba(139, 92, 246, 0.15);
  color: #8b5cf6;
}
```

### AI Indicator

When showing AI-generated content:

```
┌──────────────────────────────────────┐
│ ✨ AI Generated                      │
│ ──────────────────────────────────── │
│ describe('Parser', () => {           │
│   it('should parse...', () => {      │
│     ...                              │
│   });                                │
│ });                                  │
└──────────────────────────────────────┘
```

```css
.testgen-ai-indicator {
  display: flex;
  align-items: center;
  gap: 4px;
  color: var(--testgen-ai-accent);
  font-size: 0.75rem;
}

.testgen-ai-indicator::before {
  content: "✨";
}
```

---

## Usage Guidelines

### Do's

- Use the full name "SWE TestGen" in headers and formal contexts
- Use the icon + name lockup in navigation and panels
- Apply the green checkmark color for success states
- Maintain visual consistency with SWE Studio's design language
- Use "AI-powered" when describing the generation capability

### Don'ts

- Don't use "TestGen" without "SWE" prefix in isolation
- Don't change the checkmark to a different color
- Don't use the icon without the brackets
- Don't create a separate, disconnected visual identity from SWE Studio
- Don't overuse the AI purple accent (reserve for AI-specific indicators)

### Sub-brand Relationship

```
SWE Studio (Parent Brand)
├── SWE TestGen (Sub-brand - QA Module)
├── SWE Agent (Sub-brand - AI Assistant)
└── SWQ Engine (Sub-brand - Quality Analysis)
```

---

## File Assets

### Asset Locations

```
gui/frontend/
├── public/
│   ├── icons/
│   │   ├── testgen-icon-16.svg
│   │   ├── testgen-icon-24.svg
│   │   ├── testgen-icon-32.svg
│   │   └── testgen-icon-64.svg
│   └── images/
│       └── testgen-logo-horizontal.svg
├── src/
│   ├── components/
│   │   └── icons/
│   │       └── TestGenIcon.tsx
│   └── styles/
│       └── testgen.css
```

### Export Formats

| Format | Sizes | Usage |
|--------|-------|-------|
| SVG | Scalable | Web, UI components |
| PNG | 16, 24, 32, 64, 128, 256 | Favicons, app icons |
| ICO | 16, 32, 48 | Windows favicon |

---

## Voice & Tone

### Writing Style

- **Clear:** Avoid jargon, explain technical concepts simply
- **Confident:** "Generates tests" not "tries to generate tests"
- **Helpful:** Focus on user benefit, not technical implementation
- **Concise:** Short sentences, scannable content

### Example Copy

**Good:**
> "Generated 12 tests with 87% estimated coverage"

**Avoid:**
> "The AI model has processed your code and attempted to generate approximately 12 test cases which may provide around 87% coverage"

### Terminology

| Use | Don't Use |
|-----|-----------|
| Generate tests | Create tests |
| Coverage target | Coverage goal |
| AI-powered | AI-based, ML-driven |
| Test framework | Testing library |
| Edge cases | Corner cases, boundary conditions |

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-12-16 | 1.0 | Development Team | Initial branding guide |
