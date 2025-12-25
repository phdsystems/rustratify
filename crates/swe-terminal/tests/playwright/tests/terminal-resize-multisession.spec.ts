import { test, expect } from '@playwright/test';

/**
 * Terminal Resize and Multiple Sessions Tests
 *
 * Tests:
 * - Resizing terminal sessions
 * - Managing multiple concurrent sessions
 * - Session isolation
 */

function encodeBase64(str: string): string {
  return Buffer.from(str).toString('base64');
}

test.describe('Terminal Resize', () => {
  test('should resize a terminal session', async ({ request }) => {
    // Create session
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Resize to larger dimensions
    const resizeResponse = await request.put(`/sessions/${session_id}/resize`, {
      data: {
        rows: 40,
        cols: 160,
      },
    });

    expect(resizeResponse.status()).toBe(200);
  });

  test('should resize to smaller dimensions', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 40, cols: 160 },
    });
    const { session_id } = await createResponse.json();

    const resizeResponse = await request.put(`/sessions/${session_id}/resize`, {
      data: {
        rows: 20,
        cols: 60,
      },
    });

    expect(resizeResponse.status()).toBe(200);
  });

  test('should resize to minimum dimensions', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    const resizeResponse = await request.put(`/sessions/${session_id}/resize`, {
      data: {
        rows: 1,
        cols: 1,
      },
    });

    expect(resizeResponse.status()).toBe(200);
  });

  test('should resize to very large dimensions', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    const resizeResponse = await request.put(`/sessions/${session_id}/resize`, {
      data: {
        rows: 100,
        cols: 300,
      },
    });

    expect(resizeResponse.status()).toBe(200);
  });

  test('should handle multiple resize operations', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Resize multiple times
    const sizes = [
      { rows: 30, cols: 120 },
      { rows: 20, cols: 60 },
      { rows: 50, cols: 200 },
      { rows: 24, cols: 80 },
    ];

    for (const size of sizes) {
      const response = await request.put(`/sessions/${session_id}/resize`, {
        data: size,
      });
      expect(response.status()).toBe(200);
    }
  });

  test('should fail to resize non-existent session', async ({ request }) => {
    const response = await request.put('/sessions/999999/resize', {
      data: {
        rows: 30,
        cols: 120,
      },
    });

    expect(response.status()).toBe(404);
  });

  test('should resize and continue I/O operations', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Write before resize
    await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64('echo before\n') },
    });

    // Resize
    await request.put(`/sessions/${session_id}/resize`, {
      data: { rows: 30, cols: 120 },
    });

    // Write after resize
    const writeResponse = await request.post(`/sessions/${session_id}/write`, {
      data: { data: encodeBase64('echo after\n') },
    });

    expect(writeResponse.status()).toBe(200);
  });
});

test.describe('Multiple Sessions', () => {
  test('should manage multiple concurrent sessions', async ({ request }) => {
    // Create 5 sessions
    const sessions = [];
    for (let i = 0; i < 5; i++) {
      const response = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const data = await response.json();
      sessions.push(data.session_id);
    }

    expect(sessions.length).toBe(5);

    // Verify all sessions are unique
    const uniqueSessions = new Set(sessions);
    expect(uniqueSessions.size).toBe(5);

    // Verify all sessions exist
    const listResponse = await request.get('/sessions');
    const allSessions = await listResponse.json();

    for (const sessionId of sessions) {
      const found = allSessions.find((s: any) => s.id === sessionId);
      expect(found).toBeDefined();
    }
  });

  test('should write to different sessions independently', async ({ request }) => {
    // Create two sessions
    const session1Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session1 } = await session1Response.json();

    const session2Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session2 } = await session2Response.json();

    // Write different commands to each
    const write1 = await request.post(`/sessions/${session1}/write`, {
      data: { data: encodeBase64('echo session1\n') },
    });
    expect(write1.status()).toBe(200);

    const write2 = await request.post(`/sessions/${session2}/write`, {
      data: { data: encodeBase64('echo session2\n') },
    });
    expect(write2.status()).toBe(200);
  });

  test('should resize different sessions independently', async ({ request }) => {
    const session1Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session1 } = await session1Response.json();

    const session2Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session2 } = await session2Response.json();

    // Resize to different dimensions
    const resize1 = await request.put(`/sessions/${session1}/resize`, {
      data: { rows: 30, cols: 120 },
    });
    expect(resize1.status()).toBe(200);

    const resize2 = await request.put(`/sessions/${session2}/resize`, {
      data: { rows: 50, cols: 200 },
    });
    expect(resize2.status()).toBe(200);
  });

  test('should close individual sessions without affecting others', async ({ request }) => {
    // Create three sessions
    const sessions = [];
    for (let i = 0; i < 3; i++) {
      const response = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const data = await response.json();
      sessions.push(data.session_id);
    }

    // Close the middle session
    await request.delete(`/sessions/${sessions[1]}`);

    // Verify other sessions still exist
    const session0 = await request.get(`/sessions/${sessions[0]}`);
    expect(session0.status()).toBe(200);

    const session2 = await request.get(`/sessions/${sessions[2]}`);
    expect(session2.status()).toBe(200);

    // Verify closed session is gone
    const closedSession = await request.get(`/sessions/${sessions[1]}`);
    expect(closedSession.status()).toBe(404);
  });

  test('should handle many concurrent operations', async ({ request }) => {
    // Create session
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Perform many operations concurrently
    const operations = [
      request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64('echo 1\n') },
      }),
      request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64('echo 2\n') },
      }),
      request.get(`/sessions/${session_id}`),
      request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64('echo 3\n') },
      }),
    ];

    const results = await Promise.all(operations);

    results.forEach(result => {
      expect(result.ok()).toBe(true);
    });
  });

  test('should maintain session isolation', async ({ request }) => {
    // Create two sessions
    const session1Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session1 } = await session1Response.json();

    const session2Response = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id: session2 } = await session2Response.json();

    // Get info for both
    const info1Response = await request.get(`/sessions/${session1}`);
    const info1 = await info1Response.json();

    const info2Response = await request.get(`/sessions/${session2}`);
    const info2 = await info2Response.json();

    // Verify they have different metadata
    expect(info1.id).not.toBe(info2.id);
    expect(info1.title).not.toBe(info2.title);
  });

  test('should handle session cleanup', async ({ request }) => {
    // Create multiple sessions
    const sessionIds = [];
    for (let i = 0; i < 5; i++) {
      const response = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const data = await response.json();
      sessionIds.push(data.session_id);
    }

    // Close all sessions
    for (const id of sessionIds) {
      await request.delete(`/sessions/${id}`);
    }

    // Verify all are closed
    for (const id of sessionIds) {
      const response = await request.get(`/sessions/${id}`);
      expect(response.status()).toBe(404);
    }
  });
});

test.describe('Session Stress Tests', () => {
  test('should handle rapid session creation and deletion', async ({ request }) => {
    for (let i = 0; i < 10; i++) {
      // Create
      const createResponse = await request.post('/sessions', {
        data: { rows: 24, cols: 80 },
      });
      const { session_id } = await createResponse.json();

      // Immediately close
      const deleteResponse = await request.delete(`/sessions/${session_id}`);
      expect(deleteResponse.status()).toBe(200);
    }
  });

  test('should handle many writes to single session', async ({ request }) => {
    const createResponse = await request.post('/sessions', {
      data: { rows: 24, cols: 80 },
    });
    const { session_id } = await createResponse.json();

    // Write 50 commands
    for (let i = 0; i < 50; i++) {
      const response = await request.post(`/sessions/${session_id}/write`, {
        data: { data: encodeBase64(`echo ${i}\n`) },
      });
      expect(response.status()).toBe(200);
    }
  });
});
