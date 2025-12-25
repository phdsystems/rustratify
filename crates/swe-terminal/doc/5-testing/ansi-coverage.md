# ANSI Escape Code Coverage

## Overview
Terminal output passes through unchanged from Nushell → PTY → xterm.js.
ANSI escape codes are interpreted by xterm.js on the frontend.

## Supported Codes
xterm.js supports standard ANSI/VT100 escape sequences:

### Text Formatting
- Bold, Dim, Italic, Underline, Blink, Reverse, Hidden
- Reset: \e[0m

### Colors (16-color)
- Foreground: \e[30-37m (standard), \e[90-97m (bright)
- Background: \e[40-47m (standard), \e[100-107m (bright)

### 256-color and True Color
- 256-color: \e[38;5;{n}m (fg), \e[48;5;{n}m (bg)
- True color: \e[38;2;{r};{g};{b}m (fg), \e[48;2;{r};{g};{b}m (bg)

### Cursor Control
- Position, Show/Hide, Save/Restore

## Testing
Nushell's decorated output (tables, colors, progress bars) renders correctly
because raw bytes pass through the PTY unchanged.

## Data Flow
Nushell → PTY stdout → Raw bytes (includes ANSI) → xterm.js → Rendered output
