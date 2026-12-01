import type { ReactNode } from "react";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { OverlayProvider, useOverlay } from "./Overlay";

function OpenOverlay({ name, children }: { name: string; children: ReactNode }) {
  const { open } = useOverlay();
  return (
    <button onClick={() => open({ title: name, content: () => children })}>
      Open {name}
    </button>
  );
}

it("returns focus to the opener of each nested overlay", async () => {
  const user = userEvent.setup();
  render(
    <OverlayProvider>
      <OpenOverlay name="parent">
        <OpenOverlay name="child"><button>Child action</button></OpenOverlay>
      </OpenOverlay>
    </OverlayProvider>,
  );

  const parentOpener = screen.getByRole("button", { name: "Open parent" });
  await user.click(parentOpener);
  const childOpener = screen.getByRole("button", { name: "Open child" });
  await user.click(childOpener);
  await user.click(screen.getByRole("button", { name: "Child action" }));

  await user.keyboard("{Escape}");
  expect(screen.getByRole("dialog", { name: "parent" })).toBeVisible();
  expect(childOpener).toHaveFocus();

  await user.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  await waitFor(() => expect(parentOpener).toHaveFocus());
});
