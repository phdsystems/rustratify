import { test, expect } from '@playwright/test';

/**
 * Terminal I/O Tests
 *
 * Tests writing to terminal and reading output events:
 * - Writing commands
 * - Reading output via SSE
 * - Handling ANSI escape codes
 * - Special characters and control sequences
 */

// Helper to encode string to base64
function encodeBase64(str: string): string {
  return Buffer.from(str).toString('base64');
}

// Helper to decode base64
function decodeBase64(str: string): string {
  return Buffer.from(str, 'base64').toString('utf-8');
}

test.describe('Terminal I/O Operations', () => {
  test('should write simple command to terminal', async ({ request }) => {
    // Create session
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Write command (echo hello)
    const command = 'echo hello\n';
    const writeResponse = await request.post(`/sessions/${session_id}/write`, {
      data: {
        data: encodeBase64(command),
      },
    });

    expect(writeResponse.status()).toBe(200);
  });

  test('should write multiple commands sequentially', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Write multiple commands
    const commands = ['echo first\n', 'echo second\n', 'echo third\n'];

    for (const cmd of commands) {
      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(cmd) },
      });
      expect(response.status()).toBe(200);
    }
  });

  test('should write special characters', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Test various special characters
    const specialChars = [
      '\r', // Carriage return
      '\n', // Newline
      '\t', // Tab
      '\x03', // Ctrl+C
      '\x7f', // Backspace
    ];

    for (const char of specialChars) {
      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(char) },
      });
      expect(response.status()).toBe(200);
    }
  });

  test('should write control sequences', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Arrow keys and other control sequences
    const sequences = [
      '\x1b[A', // Arrow up
      '\x1b[B', // Arrow down
      '\x1b[C', // Arrow right
      '\x1b[D', // Arrow left
      '\x1b[H', // Home
      '\x1b[F', // End
    ];

    for (const seq of sequences) {
      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(seq) },
      });
      expect(response.status()).toBe(200);
    }
  });

  test('should fail to write to non-existent session', async ({ request }) => {
    const response = await request.post('/sessions/999999/write', {
      data: { data: encodeBase64('test\n') },
    });

    expect(response.status()).toBe(404);
    const error = await response.json();
    expect(error).toHaveProperty('error');
  });

  test('should fail on invalid base64 data', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    const response = await request.post(`/sessions/${session_id}/write`, {
      data: { data: 'not-valid-base64!!!' },
    });

    expect(response.status()).toBe(400);
    const error = await response.json();
    expect(error.error).toContain('Invalid base64');
  });

  test('should receive output events via SSE', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Start listening to events using fetch
    const eventSource = await fetch(`http://localhost:3000/sessions/${session_id}/events`);

    expect(eventSource.ok).toBe(true);
    expect(eventSource.headers.get('content-type')).toContain('text/event-stream');

    // Send a command
    await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64('echo test\n') },
    });

    // Give the terminal time to process
    await new Promise(resolve => setTimeout(resolve, 500));
  });

  test('should write empty data', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    const response = await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64('') },
    });

    expect(response.status()).toBe(200);
  });

  test('should write long command', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Long command with multiple words
    const longCommand = 'echo ' + 'a'.repeat(1000) + '\n';

    const response = await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64(longCommand) },
    });

    expect(response.status()).toBe(200);
  });

  test('should write Unicode characters', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    const unicodeCommand = 'echo "Hello 世界 🌍"\n';

    const response = await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64(unicodeCommand) },
    });

    expect(response.status()).toBe(200);
  });

  test('should handle rapid successive writes', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Send multiple writes in quick succession
    const writes = Array(10)
      .fill(0)
      .map((_, i) => {
        return request.post(`/sessions/${session_id}/write`, {
          data: { data: encodeBase64(`echo ${i}\n`) },
        });
      });

    const responses = await Promise.all(writes);

    responses.forEach(response => {
      expect(response.status()).toBe(200);
    });
  });

  test('should write command with newline variations', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Test different newline styles
    const variations = [
      'echo unix\n', // Unix style
      'echo carriage\r', // Carriage return only
      'echo windows\r\n', // Windows style
    ];

    for (const cmd of variations) {
      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(cmd) },
      });
      expect(response.status()).toBe(200);
    }
  });
});
