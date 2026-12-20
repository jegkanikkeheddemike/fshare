import { userManager } from "./oidc";


export type ApiError = {
    status: number,
    title: string,
    detail: string,
}

export type ApiResult<T> = {
    ok: true,
    data: T,
} | {
    ok: false,
    error: ApiError
}

export const api_json = async <T>(
    endpoint: string,
    options: RequestInit = {}
): Promise<ApiResult<T>> => {
    const resp = await api_raw(endpoint, options);
    if (resp.ok) {
        return {
            ok: true,
            data: await resp.json(),
        }
    } else {
        return {
            ok: false,
            error: await resp.json()
        }
    }
}

export const api = async (
    endpoint: string,
    options: RequestInit = {}
): Promise<ApiResult<null>> => {
    const resp = await api_raw(endpoint, options);
    if (resp.ok) {
        return {
            ok: true,
            data: null,
        }
    } else {
        return {
            ok: false,
            error: await resp.json()
        }
    }

}

export const api_raw = async (
    endpoint: string,
    options: RequestInit = {}
) => {
    const user = await userManager.getUser();

    const headers = new Headers(options.headers);

    if (
        options.body &&
        !headers.has("Content-Type") &&
        !(options.body instanceof Blob) &&
        !(options.body instanceof FormData)
    ) {
        headers.set("Content-Type", "application/json");
    }

    if (user?.access_token) {
        headers.set("Authorization", `Bearer ${user.access_token}`);
    }

    return fetch(endpoint, {
        ...options,
        headers,
    });
};