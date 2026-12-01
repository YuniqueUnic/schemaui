import type { ReactNode } from "react";

/**
 * Full-screen terminal state: the session is over and there is no form left to
 * show. Shared by "saved", "timed out" and "server gone" so the three read as
 * one family rather than three different apps.
 */
export function SessionNotice({
  icon,
  title,
  message,
}: {
  icon: ReactNode;
  title: string;
  message: string;
}) {
  return (
    <div
      data-testid="session-notice"
      role="alert"
      className="flex h-screen items-center justify-center bg-background px-6 text-foreground"
    >
      <div className="max-w-md text-center space-y-4">
        <div className="flex justify-center">{icon}</div>
        <h1 className="text-xl font-semibold">{title}</h1>
        <p className="text-sm text-muted-foreground">{message}</p>
      </div>
    </div>
  );
}
