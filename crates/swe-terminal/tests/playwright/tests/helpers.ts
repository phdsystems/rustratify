/**
 * Helper utilities for terminal integration tests
 */

/**
 * Encode a string to base64 for sending to the terminal
 */
export function encodeBase64(str: string): string {
  return Buffer.from(str).toString('base64');
}

/**
 * Decode base64 string to UTF-8
 */
export function decodeBase64(str: string): string {
  return Buffer.from(str, 'base64').toString('utf-8');
}

/**
 * Common terminal control sequences
 */
export const ControlSequences = {
  // Control characters
  CTRL_C: '\x03',
  CTRL_D: '\x04',
  CTRL_Z: '\x1a',
  BACKSPACE: '\x7f',
  TAB: '\t',
  ENTER: '\n',
  CARRIAGE_RETURN: '\r',

  // Arrow keys
  ARROW_UP: '\x1b[A',
  ARROW_DOWN: '\x1b[B',
  ARROW_RIGHT: '\x1b[C',
  ARROW_LEFT: '\x1b[D',

  // Navigation
  HOME: '\x1b[H',
  END: '\x1b[F',
  PAGE_UP: '\x1b[5~',
  PAGE_DOWN: '\x1b[6~',

  // Function keys
  F1: '\x1bOP',
  F2: '\x1bOQ',
  F3: '\x1bOR',
  F4: '\x1bOS',

  // Screen control
  CLEAR_SCREEN: '\x1b[2J',
  CLEAR_LINE: '\x1b[2K',
  CURSOR_HOME: '\x1b[H',
  HIDE_CURSOR: '\x1b[?25l',
  SHOW_CURSOR: '\x1b[?25h',
};

/**
 * ANSI color codes
 */
export const AnsiColors = {
  RESET: '\x1b[0m',
  BOLD: '\x1b[1m',
  DIM: '\x1b[2m',
  UNDERLINE: '\x1b[4m',

  // Foreground colors
  BLACK: '\x1b[30m',
  RED: '\x1b[31m',
  GREEN: '\x1b[32m',
  YELLOW: '\x1b[33m',
  BLUE: '\x1b[34m',
  MAGENTA: '\x1b[35m',
  CYAN: '\x1b[36m',
  WHITE: '\x1b[37m',

  // Background colors
  BG_BLACK: '\x1b[40m',
  BG_RED: '\x1b[41m',
  BG_GREEN: '\x1b[42m',
  BG_YELLOW: '\x1b[43m',
  BG_BLUE: '\x1b[44m',
  BG_MAGENTA: '\x1b[45m',
  BG_CYAN: '\x1b[46m',
  BG_WHITE: '\x1b[47m',
};

/**
 * Helper to create a session with default settings
 */
export async function createDefaultSession(request: any) {
  const response = await request.post('/sessions', {
    data: { rows: 24, cols: 80 },
  });

  if (!response.ok()) {
    throw new Error(`Failed to create session: ${response.status()}`);
  }

  const data = await response.json();
  return data.session_id;
}

/**
 * Helper to write a command to a session
 */
export async function writeCommand(
  request: any,
  sessionId: number,
  command: string
) {
  const response = await request.post(`/sessions/${sessionId}/write`, {
    data: { data: encodeBase64(command) },
  });

  if (!response.ok()) {
    throw new Error(`Failed to write command: ${response.status()}`);
  }
}

/**
 * Helper to close a session
 */
export async function closeSession(request: any, sessionId: number) {
  const response = await request.delete(`/sessions/${sessionId}`);

  if (!response.ok() && response.status() !== 404) {
    throw new Error(`Failed to close session: ${response.status()}`);
  }
}

/**
 * Helper to resize a session
 */
export async function resizeSession(
  request: any,
  sessionId: number,
  rows: number,
  cols: number
) {
  const response = await request.put(`/sessions/${sessionId}/resize`, {
    data: { rows, cols },
  });

  if (!response.ok()) {
    throw new Error(`Failed to resize session: ${response.status()}`);
  }
}

/**
 * Wait for a specified time (for async operations)
 */
export function sleep(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms));
}

/**
 * Session info type
 */
export interface SessionInfo {
  id: number;
  title: string;
  cwd?: string;
  active: boolean;
}

/**
 * Terminal event types
 */
export interface OutputEvent {
  type: 'output';
  session_id: number;
  data: string; // base64 encoded
}

export interface ResizedEvent {
  type: 'resized';
  session_id: number;
  size: {
    rows: number;
    cols: number;
  };
}

export interface ExitedEvent {
  type: 'exited';
  session_id: number;
  exit_code?: number;
}

export interface ErrorEvent {
  type: 'error';
  session_id: number;
  message: string;
}

export type TerminalEvent = OutputEvent | ResizedEvent | ExitedEvent | ErrorEvent;
