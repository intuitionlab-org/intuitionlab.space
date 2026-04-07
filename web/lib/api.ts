const DEFAULT_BASE_URL = "http://127.0.0.1:8080";

export type ApiErrorEnvelope = {
  error: {
    code: string;
    message: string;
  };
};

export async function apiFetch<T>(path: string, init?: RequestInit): Promise<T> {
  const baseUrl =
    process.env.API_BASE_URL ??
    process.env.NEXT_PUBLIC_API_BASE_URL ??
    DEFAULT_BASE_URL;
  const response = await fetch(`${baseUrl}${path}`, init);

  if (!response.ok) {
    const payload = (await response.json()) as ApiErrorEnvelope;
    throw new Error(payload.error.message);
  }

  if (response.status === 204) {
    return undefined as T;
  }

  return (await response.json()) as T;
}
