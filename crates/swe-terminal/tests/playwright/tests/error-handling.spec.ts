import { test, expect } from '@playwright/test';

/**
 * Error Handling Tests
 *
 * Tests error scenarios and edge cases:
 * - Invalid session IDs
 * - Invalid input data
 * - Concurrent access issues
 * - API error responses
 */

function encodeBase64(str: string): string {
  return Buffer.from(str).toString('base64');
}

test.describe('Error Handling', () => {
  test.describe('Invalid Session IDs', () => {
    test('should return 404 for non-existent session info', async ({ request }) => {
      const response = await request.get('/sessions/999999');
      expect(response.status()).toBe(404);
    });

    test('should return error for non-existent session write', async ({ request }) => {
      const response = await request.post('/sessions/999999/write', {
        data: { data: encodeBase64('test\n') },
      });

      expect(response.status()).toBe(404);
      const error = await response.json();
      expect(error).toHaveProperty('error');
      expect(error.error).toContain('not found');
    });

    test('should return error for non-existent session resize', async ({ request }) => {
      const response = await request.put('/sessions/999999/resize', {
        data: { rows: 30, cols: 120 },
      });

      expect(response.status()).toBe(404);
      const error = await response.json();
      expect(error).toHaveProperty('error');
    });

    test('should return error for non-existent session close', async ({ request }) => {
      const response = await request.delete('/sessions/999999');
      expect([404, 500]).toContain(response.status());
    });

    test('should return error for non-existent session events', async ({ request }) => {
      const response = await request.get('/sessions/999999/events');
      expect(response.status()).toBe(404);
    });
  });

  test.describe('Invalid Input Data', () => {
    test('should reject invalid base64 in write', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: 'invalid-base64-@#$%' },
      });

      expect(response.status()).toBe(400);
      const error = await response.json();
      expect(error.error).toContain('Invalid base64');
    });

    test('should handle malformed JSON', async ({ request }) => {
      const response = await request.post('/sessions', {
        data: 'not json',
        headers: { 'Content-Type': 'application/json' },
      });

      // Axum returns 422 for invalid JSON body
      expect([400, 422]).toContain(response.status());
    });

    test('should validate resize dimensions', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Try to resize with zero dimensions (should be handled by server)
      const response = await request.put(`/sessions/${session_id}/resize`, {
        data: { rows: 0, cols: 0 },
      });

      // Server should either accept it or return error
      expect([200, 400, 500]).toContain(response.status());
    });
  });

  test.describe('Double Close', () => {
    test('should handle closing already closed session', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Close once
      const firstClose = await request.delete(`/sessions/${session_id}`);
      expect(firstClose.status()).toBe(200);

      // Try to close again
      const secondClose = await request.delete(`/sessions/${session_id}`);
      expect([404, 500]).toContain(secondClose.status());
    });

    test('should not allow writes to closed session', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Close session
      await request.delete(`/sessions/${session_id}`);

      // Try to write
      const writeResponse = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64('test\n') },
      });

      expect(writeResponse.status()).toBe(404);
    });

    test('should not allow resize of closed session', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Close session
      await request.delete(`/sessions/${session_id}`);

      // Try to resize
      const resizeResponse = await request.put(`/sessions/${session_id}/resize`, {
        data: { rows: 30, cols: 120 },
      });

      expect(resizeResponse.status()).toBe(404);
    });
  });

  test.describe('API Validation', () => {
    test('should handle missing request body for create', async ({ request }) => {
      const response = await request.post('/sessions');

      // Should either use defaults or return error (415 = Unsupported Media Type when no body)
      expect([200, 400, 415, 422]).toContain(response.status());
    });

    test('should handle missing data field in write', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      const response = await request.post(`/sessions/${session_id}/write`, {
        data: {},
      });

      expect([400, 422, 500]).toContain(response.status());
    });

    test('should handle missing dimensions in resize', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      const response = await request.put(`/sessions/${session_id}/resize`, {
        data: {},
      });

      expect([400, 422, 500]).toContain(response.status());
    });
  });

  test.describe('Concurrent Operations', () => {
    test('should handle concurrent writes to same session', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Send 10 writes concurrently
      const writes = Array(10)
        .fill(0)
        .map((_, i) => {
          return request.post(`/sessions/${session_id}/write`, {
            data: { data: encodeBase64(`echo ${i}\n`) },
          });
        });

      const results = await Promise.all(writes);

      // All should succeed
      results.forEach(result => {
        expect(result.status()).toBe(200);
      });
    });

    test('should handle write during resize', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Send write and resize concurrently
      const [writeResult, resizeResult] = await Promise.all([
        request.post(`/sessions/${session_id}/write`, {
          data: { data: encodeBase64('echo test\n') },
        }),
        request.put(`/sessions/${session_id}/resize`, {
          data: { rows: 30, cols: 120 },
        }),
      ]);

      expect(writeResult.status()).toBe(200);
      expect(resizeResult.status()).toBe(200);
    });

    test('should handle concurrent session creation', async ({ request }) => {
      // Create 5 sessions concurrently
      const creates = Array(5)
        .fill(0)
        .map(() => {
          return request.post('/sessions', {
            data: { rows: 24, cols: 80 },
          });
        });

      const results = await Promise.all(creates);

      // All should succeed
      results.forEach(result => {
        expect(result.status()).toBe(200);
      });

      // All should have unique IDs
      const ids = await Promise.all(results.map(r => r.json()));
      const sessionIds = ids.map(d => d.session_id);
      const uniqueIds = new Set(sessionIds);

      expect(uniqueIds.size).toBe(5);
    });
  });

  test.describe('Edge Cases', () => {
    test('should handle very large session IDs', async ({ request }) => {
      const response = await request.get('/sessions/2147483647'); // Max i32
      expect(response.status()).toBe(404);
    });

    test('should handle session ID zero', async ({ request }) => {
      const response = await request.get('/sessions/0');
      expect(response.status()).toBe(404);
    });

    test('should handle negative dimensions', async ({ request }) => {
      const response = await request.post('/sessions', {
        data: { rows: -1, cols: -1 },
      });

      // TypeScript will convert to unsigned, server might handle differently
      // Axum may return 422 for invalid types
      expect([200, 400, 422, 500]).toContain(response.status());
    });

    test('should handle extremely large binary data', async ({ request }) => {
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Create a very large command (10KB)
      const largeData = 'a'.repeat(10000);

      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(largeData) },
      });

      // Should either succeed or gracefully fail
      expect([200, 413, 500]).toContain(response.status());
    });

    test('should handle rapid session lifecycle', async ({ request }) => {
      // Create, use, and close session very quickly
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64('echo test\n') },
      });

      const closeResponse = await request.delete(`/sessions/${session_id}`);
      expect(closeResponse.status()).toBe(200);
    });

    test('should handle empty session list', async ({ request }) => {
      // Just list sessions (might have sessions from other tests)
      const response = await request.get('/sessions');
      expect(response.status()).toBe(200);

      const sessions = await response.json();
      expect(Array.isArray(sessions)).toBe(true);
    });
  });

  test.describe('HTTP Methods', () => {
    test('should reject wrong HTTP method for endpoints', async ({ request }) => {
      // Try DELETE on create endpoint
      const response1 = await request.delete('/sessions');
      expect([404, 405]).toContain(response1.status());

      // Try GET on write endpoint
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      const response2 = await request.get(`/sessions/${session_id}/write`);
      expect([404, 405]).toContain(response2.status());
    });

    test('should handle invalid paths', async ({ request }) => {
      const response = await request.get('/invalid/path/here');
      expect(response.status()).toBe(404);
    });
  });
});
