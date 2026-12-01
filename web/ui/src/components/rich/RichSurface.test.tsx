import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { RichSurface } from "./RichSurface";
import { RichAssetsProvider } from "./RichAssetsProvider";
import { HoverPreviewProvider } from "./HoverPreviewLayer";
import { ThemeProvider } from "../../theme";
import { richContentId } from "../../lib/richId";
import type { RichContent } from "../../types";

const SVG_SOURCE = `<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>`;
const figure: RichContent = { type: "svg", source: SVG_SOURCE };

const ASSETS = {
  [richContentId("svg", SVG_SOURCE)]: {
    kind: "svg" as const,
    svg: { body: "<svg viewBox='0 0 24 24'></svg>", width: 24, height: 24 },
  },
};

function rendered(
  content: RichContent,
  assets?: Record<string, import("../../types").RichAsset> | null,
  variant: "block" | "thumb" | "mini" = "block",
) {
  return render(
    <ThemeProvider>
      <RichAssetsProvider assets={assets}>
        <RichSurface content={content} variant={variant} />
      </RichAssetsProvider>
    </ThemeProvider>,
  );
}

describe("RichSurface", () => {
  const chart: RichContent = { type: "image", src: "https://example.com/chart.png", alt: "Weekly chart" };
  const chartId = richContentId("image", chart.src);

  it("loads a declared session URL and exposes the author's alt text", () => {
    rendered(chart, { [chartId]: {
      kind: "image", mime: "image/png", width: 320, height: 160,
      data: { kind: "url", value: "/api/v1/assets/0123456789abcdef0123456789abcdef/1234567890abcdef" },
    } });
    expect(screen.getByRole("img", { name: "Weekly chart" }).getAttribute("src")).toBe("/api/v1/assets/0123456789abcdef0123456789abcdef/1234567890abcdef");
  });

  it("keeps a failed remote image readable without loading it or nesting a link in a menu option", () => {
    const assets = { [chartId]: { kind: "failed" as const, message: "Host policy", image_error: { kind: "remote_disabled" as const } } };
    const mini = rendered(chart, assets, "mini");
    expect(screen.getByText("Weekly chart")).toBeTruthy();
    expect(screen.queryByRole("link")).toBeNull();
    expect(screen.queryByRole("img")).toBeNull();
    mini.unmount();
    rendered(chart, assets, "thumb");
    expect(screen.getByText("Remote images are off")).toBeTruthy();
    expect(screen.queryByText("Host policy")).toBeNull();
    expect(screen.getByRole("link").getAttribute("href")).toBe(chart.src);
    expect(screen.queryByRole("img")).toBeNull();
  });

  it("renders a sanitised svg asset as live markup", () => {
    const view = rendered(figure, {
      [richContentId("svg", SVG_SOURCE)]: {
        kind: "svg",
        svg: { body: "<svg viewBox='0 0 24 24'></svg>", width: 24, height: 24 },
      },
    });
    expect(view.container.querySelector("svg")).toBeTruthy();
  });

  it("falls back to the source when no asset exists — quietly, not as an error", () => {
    rendered(figure, null);
    expect(screen.getByText(SVG_SOURCE)).toBeTruthy();
    expect(screen.queryByText(/could not be rendered/i)).toBeNull();
  });

  it("shows a parse failure next to the source", () => {
    rendered(figure, {
      [richContentId("svg", SVG_SOURCE)]: { kind: "failed", message: "not an <svg> document" },
    });
    expect(screen.getByText(/not an <svg> document/)).toBeTruthy();
    expect(screen.getByText(SVG_SOURCE)).toBeTruthy();
  });

  it("mounts sanitised html from a markdown asset", () => {
    const source = "# Notes";
    rendered({ type: "markdown", source }, {
      [richContentId("markdown", source)]: { kind: "html", html: "<h1>Notes</h1>" },
    });
    expect(screen.getByText("Notes").tagName).toBe("H1");
  });

  describe("markdown tables", () => {
    const source = "| a | b |\n| - | - |\n| 1 | 2 |";
    const html =
      "<table><thead><tr><th>a</th><th>b</th></tr></thead><tbody><tr><td>1</td><td>2</td></tr></tbody></table>";

    it("mount inside the styled .rich-prose scope", () => {
      const { container } = rendered(
        { type: "markdown", source },
        { [richContentId("markdown", source)]: { kind: "html", html } },
      );

      const scope = container.querySelector(".rich-prose");
      expect(scope).toBeTruthy();
      expect(scope?.querySelector("table th")).toBeTruthy();
      expect(scope?.querySelectorAll("td")).toHaveLength(2);
    });

    it("do not depend on a typography plugin that was never installed", () => {
      const { container } = rendered(
        { type: "markdown", source },
        { [richContentId("markdown", source)]: { kind: "html", html } },
      );

      // `prose` is @tailwindcss/typography's class; with no plugin it styles
      // nothing, which is how tables lost their borders.
      expect(container.querySelector(".prose")).toBeNull();
    });
  });

  it("wraps thumb and block variants as interactive figures", () => {
    for (const variant of ["thumb", "block"] as const) {
      const { container, unmount } = rendered(figure, ASSETS, variant);
      expect(container.querySelector("span.cursor-zoom-in")).toBeTruthy();
      unmount();
    }
  });
});

describe("RichSurface interactions", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
  });
  afterEach(() => {
    vi.useRealTimers();
    localStorage.removeItem("schemaui-locale");
  });

  it("a mini keeps only the hover enlargement — its click belongs to the select", async () => {
    const { container } = render(
      <ThemeProvider>
        <HoverPreviewProvider>
          <RichAssetsProvider assets={ASSETS}>
            <RichSurface content={figure} variant="mini" title="Mini figure" />
          </RichAssetsProvider>
        </HoverPreviewProvider>
      </ThemeProvider>,
    );
    // No click affordance…
    expect(container.querySelector("span.cursor-zoom-in")).toBeNull();
    // …but hovering still enlarges through the shared layer.
    fireEvent.mouseEnter(container.querySelector("span")!);
    await vi.advanceTimersByTimeAsync(250);
    const previews = document.body.querySelectorAll('[role="img"]');
    expect(previews.length).toBeGreaterThan(0);
  });
});
