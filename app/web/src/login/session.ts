import { ErrorResponse, UserManager } from "oidc-client-ts";
import { ApiError } from "../api/api.ts";
import type { Session } from "../api/http.ts";

export interface LoginSettings {
  /** The user pool, which publishes the login addresses and keys. */
  authority: string;
  clientId: string;
  /** The address of the login page. */
  domain: string;
}

/** Cognito accepts only this exact address. */
const HOME = `${location.origin}/`;

export function createManager({ authority, clientId }: LoginSettings): UserManager {
  // The library uses the code flow with PKCE, and renews the token by itself.
  return new UserManager({ authority, client_id: clientId, redirect_uri: HOME, scope: "openid" });
}

/** Gives the API client the token of the person who logged in. */
export function createSession(manager: UserManager): Session {
  return {
    async token() {
      let user = await manager.getUser();
      // After the laptop sleeps, the token can be old and not renewed yet.
      if (user?.expired) {
        user = await manager.signinSilent().catch((error) => {
          // Cognito said no. Any other error is the connection.
          if (error instanceof ErrorResponse) {
            return null;
          }
          throw new ApiError("unavailable");
        });
      }
      return user?.access_token;
    },
    end: () => manager.removeUser(),
  };
}

/** Closes the session in this tab and in Cognito, which does not use the standard address. */
export async function logOut(manager: UserManager, { clientId, domain }: LoginSettings, go = (url: string) => location.assign(url)) {
  await manager.removeUser();
  go(`${domain}/logout?${new URLSearchParams({ client_id: clientId, logout_uri: HOME })}`);
}
