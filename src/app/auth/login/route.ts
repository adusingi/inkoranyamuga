import { getSignInUrl, getSignUpUrl } from "@workos-inc/authkit-nextjs";
import { NextRequest, NextResponse } from "next/server";
import { getWorkosRedirectUri } from "@/lib/workos-auth";

export async function GET(request: NextRequest) {
  const next = request.nextUrl.searchParams.get("next");
  const returnTo = next && next.startsWith("/") ? next : "/get-api-key";
  const mode = request.nextUrl.searchParams.get("mode");
  const redirectUri = getWorkosRedirectUri();

  const url =
    mode === "sign-up"
      ? await getSignUpUrl({ returnTo, redirectUri })
      : await getSignInUrl({ returnTo, redirectUri });

  return NextResponse.redirect(url);
}
