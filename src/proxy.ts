import { authkitProxy } from "@workos-inc/authkit-nextjs";
import { getWorkosRedirectUri } from "@/lib/workos-auth";

export default authkitProxy({
  redirectUri: getWorkosRedirectUri(),
});

export const config = {
  matcher: ["/api/keys/request", "/auth/me"],
};
