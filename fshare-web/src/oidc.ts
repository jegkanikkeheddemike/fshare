import { UserManager, WebStorageStateStore } from "oidc-client-ts";

export const userManager = new UserManager({
    authority: "https://auth.f-skipper.com/realms/skippernet",
    client_id: "fshare-webauth",
    redirect_uri: window.location.origin + "/auth_callback",
    post_logout_redirect_uri: window.location.origin + "/auth_callback",
    scope: "openid profile email offline_access",
    userStore: new WebStorageStateStore({
        store: window.localStorage,
    }),
});