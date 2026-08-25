import { setToken } from '$lib/api/client';

// inject auth token from localStorage on every client-side navigation
export async function init() {
  const token = localStorage.getItem('auth_token');
  if (token) setToken(token);
}
