export interface ApiEnvelope {
  ok?: boolean;
  error?: string;
}

function getApiBase(): string {
  const raw = (import.meta.env?.VITE_API_BASE as string | undefined) ?? "";
  return raw.trim().replace(/\/+$/, "");
}

export async function requestWebApi<T extends ApiEnvelope>(
  path: string,
  init?: RequestInit,
): Promise<T> {
  const url = `${getApiBase()}${path}`;
  let response: Response;
  try {
    response = await fetch(url, {
      ...init,
      headers: {
        "Content-Type": "application/json",
        ...(init?.headers ?? {}),
      },
    });
  } catch (err: unknown) {
    const detail = err instanceof Error ? err.message : String(err);
    throw new Error(`无法连接 Web 合规服务（${detail}）`);
  }

  let payload: T;
  try {
    payload = (await response.json()) as T;
  } catch {
    throw new Error(`服务响应异常（HTTP ${response.status}）`);
  }

  if (!response.ok || payload.ok === false) {
    throw new Error(payload.error || `服务请求失败（HTTP ${response.status}）`);
  }
  return payload;
}
