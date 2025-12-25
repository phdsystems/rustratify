import { test, expect } from '@playwright/test';

/**
 * Session Creation and Lifecycle Tests
 *
 * Tests the basic lifecycle of terminal sessions:
 * - Creating sessions
 * - Listing sessions
 * - Getting session info
 * - Closing sessions
 */

test.describe('Session Creation and Lifecycle', () => {
  test('should create a terminal session with default settings', async ({ request }) => {
    const response = await request.post('/sessions', {
      data: {
        rows: 24,
        cols: 80,
      },
    });

    expect(response.status()).toBe(200);
    const data = await response.json();

    expect(data).toHaveProperty('session_id');
    expect(typeof data.session_id).toBe('number');
    expect(data.session_id).toBeGreaterThan(0);
  });

  test('should create multiple sessions with unique IDs', async ({ request }) => {
    const session1Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const session1 = await session1Response.json();

    const session2Response = await request.post('/sessions', {
      data: { rows: 30, cols: 120 },
    });
    const session2 = await session2Response.json();

    expect(session1.session_id).not.toBe(session2.session_id);
  });

  test('should create session with custom dimensions', async ({ request }) => {
    const response = await request.post('/sessions', {
      data: {
        rows: 50,
        cols: 200,
      },
    });

    expect(response.status()).toBe(200);
    const data = await response.json();
    expect(data.session_id).toBeGreaterThan(0);
  });

  test('should list all active sessions', async ({ request }) => {
    // Create a few sessions
    const session1 = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const session1Data = await session1.json();

    const session2 = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const session2Data = await session2.json();

    // List sessions
    const listResponse = await request.get('/sessions');
    expect(listResponse.status()).toBe(200);

    const sessions = await listResponse.json();
    expect(Array.isArray(sessions)).toBe(true);
    expect(sessions.length).toBeGreaterThanOrEqual(2);

    // Verify our sessions are in the list
    const sessionIds = sessions.map((s: any) => s.id);
    expect(sessionIds).toContain(session1Data.session_id);
    expect(sessionIds).toContain(session2Data.session_id);
  });

  test('should get information about a specific session', async ({ request }) => {
    // Create session
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Get session info
    const infoResponse = await request.get(`/sessions/${session_id}`);
    expect(infoResponse.status()).toBe(200);

    const info = await infoResponse.json();
    expect(info).toHaveProperty('id', session_id);
    expect(info).toHaveProperty('title');
    expect(info).toHaveProperty('active', true);
    expect(typeof info.title).toBe('string');
  });

  test('should return 404 for non-existent session', async ({ request }) => {
    const response = await request.get('/sessions/999999');
    expect(response.status()).toBe(404);
  });

  test('should close a session', async ({ request }) => {
    // Create session
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Verify session exists
    const checkResponse = await request.get(`/sessions/${session_id}`);
    expect(checkResponse.status()).toBe(200);

    // Close session
    const closeResponse = await request.delete(`/sessions/${session_id}`);
    expect(closeResponse.status()).toBe(200);

    // Verify session is gone
    const verifyResponse = await request.get(`/sessions/${session_id}`);
    expect(verifyResponse.status()).toBe(404);
  });

  test('should handle closing non-existent session gracefully', async ({ request }) => {
    const response = await request.delete('/sessions/999999');
    // Should return error status
    expect([404, 500]).toContain(response.status());
  });

  test('should track session metadata', async ({ request }) => {
    const response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await response.json();

    const infoResponse = await request.get(`/sessions/${session_id}`);
    const info = await infoResponse.json();

    // Verify metadata structure
    expect(info).toHaveProperty('id');
    expect(info).toHaveProperty('title');
    expect(info).toHaveProperty('active');

    // Title should include session ID
    expect(info.title).toContain(session_id.toString());
  });

  test('should maintain session state across API calls', async ({ request }) => {
    const response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await response.json();

    // Get info multiple times
    const info1Response = await request.get(`/sessions/${session_id}`);
    const info1 = await info1Response.json();

    const info2Response = await request.get(`/sessions/${session_id}`);
    const info2 = await info2Response.json();

    // Should return consistent data
    expect(info1).toEqual(info2);
  });
});
