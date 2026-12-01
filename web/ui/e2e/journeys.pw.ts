import { spawn } from "node:child_process";
import { mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test as base, type Page } from "@playwright/test";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const binary = process.env.SCHEMAUI_BIN ?? join(root, "target", "debug", "schemaui");

function answers(text = "before", number = 5) {
  return {
    simpleTypes: { text },
    simpleArrays: { strings: ["delete me", "keep me"] },
    objectArray: [{ key: "remove", value: "old" }, { key: "keep", value: "original" }],
    deepNesting: { level1: { level2: { level3: { level4: { level5AnyOf: [number] } } } } },
  };
}

interface Session {
  draft: string;
  output: string;
  closed: Promise<{ code: number | null; signal: NodeJS.Signals | null }>;
  stdout: () => string;
  kill: () => void;
}

const test = base.extend<{ gallery: boolean; session: Session }>({
  gallery: [false, { option: true }],
  session: async ({ page, gallery }, runTest, info) => {
    const home = info.outputPath("session");
    await mkdir(home, { recursive: true });
    const draft = join(home, "draft.json");
    const output = join(home, "answer.json");
    const schema = gallery
      ? "examples/rich-content.schema.json"
      : "tests/schemas/test-comprehensive.schema.json";
    const config = gallery
      ? join(root, "examples/rich-content-defaults.json")
      : join(home, "initial.json");
    if (!gallery) await writeFile(config, JSON.stringify(answers()));

    const child = spawn(binary, [
      "web", "--host", "127.0.0.1", "--port", "0", "--timeout", "90",
      "-s", join(root, schema), "-c", config, "--draft", draft, "-o", output, "-o", "-",
    ], { cwd: home, env: { ...process.env, SCHEMAUI_HOME: home }, stdio: ["ignore", "pipe", "pipe"] });
    const ready = Promise.withResolvers<string>();
    let stdout = "";
    let stderr = "";
    child.stdout.setEncoding("utf8").on("data", (chunk: string) => { stdout += chunk; });
    child.stderr.setEncoding("utf8").on("data", (chunk: string) => {
      stderr += chunk;
      const match = stderr.match(/UI available at (http:\/\/127\.0\.0\.1:\d+\/)/);
      if (match) ready.resolve(match[1]);
    });
    child.once("error", ready.reject);
    const closed: Session["closed"] = new Promise((resolve) => child.once("close", (code, signal) => {
      ready.reject(new Error(`schemaui exited before announcing a URL (${signal ?? code}): ${stderr}`));
      resolve({ code, signal });
    }));
    const deadline = setTimeout(() => {
      ready.reject(new Error(`schemaui did not announce a URL: ${stderr}`));
    }, 20_000);
    const kill = () => {
      if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
    };
    try {
      await page.goto(await ready.promise);
      const title = gallery ? "Rich content gallery" : "Comprehensive Test Schema";
      await expect(page.getByRole("heading", { name: title, exact: true })).toBeVisible();
      await runTest({ draft, output, closed, stdout: () => stdout, kill });
    } finally {
      clearTimeout(deadline);
      kill();
      await closed;
      if (info.status !== info.expectedStatus) {
        await info.attach("schemaui stderr", { body: stderr, contentType: "text/plain" });
      }
    }
  },
});

function textField(page: Page) {
  return page.getByRole("region", { name: "1. Simple Types", exact: true }).getByRole("textbox");
}

function previewPane(page: Page) {
  const copy = page.getByRole("button", { name: "Copy", exact: true });
  return page.getByRole("complementary").filter({ has: copy });
}

async function expectPreview(page: Page, expected: unknown) {
  const code = previewPane(page).getByRole("code");
  await expect.poll(async () => JSON.parse((await code.textContent()) || "null")).toEqual(expected);
}

async function expectWritten(session: Session, expected: unknown) {
  expect(await session.closed).toEqual({ code: 0, signal: null });
  expect(JSON.parse(session.stdout())).toEqual(expected);
  expect(JSON.parse(await readFile(session.output, "utf8"))).toEqual(expected);
}

async function expectNoOutput(session: Session) {
  expect(session.stdout()).toBe("");
  await expect(stat(session.output)).rejects.toMatchObject({ code: "ENOENT" });
}

async function confirmDiscard(page: Page) {
  await page.getByRole("button", { name: "Exit without saving", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Exit without saving?" });
  await dialog.getByRole("button", { name: "Exit without saving", exact: true }).click();
}

test("edits update the JSON preview at the original string and deep numeric paths", async ({ page, session }) => {
  await textField(page).fill("edited string");
  await page.getByRole("region", { name: "8. Deep Nesting Test" }).getByRole("spinbutton").fill("42");
  const expected = answers("edited string", 42);
  await expectPreview(page, expected);
  await page.getByRole("button", { name: "Exit", exact: true }).click();
  await expectWritten(session, expected);
});

test("scalar and object arrays retain added items and remove the chosen rows", async ({ page, session }) => {
  await page.getByRole("button", { name: "String Array", exact: true }).click();
  const main = page.getByRole("main");
  await main.getByRole("button", { name: "+ Add entry" }).click();
  const strings = main.getByRole("textbox");
  await expect(strings).toHaveCount(3);
  await strings.nth(2).fill("new string");
  await expect(strings.first()).toHaveValue("delete me");
  await main.getByRole("button", { name: "Remove", exact: true }).first().click();
  const expected = { ...answers(), simpleArrays: { strings: ["keep me", "new string"] } };
  await expectPreview(page, expected);

  await page.getByRole("navigation", { name: "Sections" }).getByRole("button", { name: "General", exact: true }).click();
  const objects = page.getByRole("region", { name: "7. Array of Objects", exact: true });
  await objects.getByRole("button", { name: "+ Add entry" }).click();
  const editor = page.getByRole("dialog", { name: "7. Array of Objects · Item 3" });
  await editor.getByRole("textbox").nth(0).fill("new key");
  await editor.getByRole("textbox").nth(1).fill("new value");
  await editor.getByRole("button", { name: "Done" }).click();
  await objects.getByRole("button", { name: "Remove", exact: true }).first().click();
  expected.objectArray = [{ key: "keep", value: "original" }, { key: "new key", value: "new value" }];
  await expectPreview(page, expected);
  await page.getByRole("button", { name: "Exit", exact: true }).click();
  await expectWritten(session, expected);
});

test.describe("the two exits", () => {
  test("submit writes the current form to stdout and the output file", async ({ page, session }) => {
    await textField(page).fill("current answer");
    await page.getByRole("button", { name: "Exit", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Session Ended" })).toBeVisible();
    await expectWritten(session, answers("current answer"));
  });

  test("untouched cancellation exits 130 without writing anything", async ({ page, session }) => {
    await page.getByRole("button", { name: "Exit without saving", exact: true }).click();
    await expect(page.getByRole("heading", { name: "Session cancelled. No answers were submitted." })).toBeVisible();
    expect(await session.closed).toEqual({ code: 130, signal: null });
    await expectNoOutput(session);
  });

  test("save then edit then discard writes only the saved snapshot", async ({ page, session }) => {
    await textField(page).fill("saved answer");
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect(page.getByText("Draft saved", { exact: true })).toBeVisible();
    await textField(page).fill("discard this edit");
    await confirmDiscard(page);
    await expect(page.getByRole("heading", { name: "Session Ended" })).toBeVisible();
    await expectWritten(session, answers("saved answer"));
  });

  test("a failed draft write leaves cancellation at 130 with no outputs", async ({ page, session }) => {
    // A directory at the draft's destination makes the atomic file replacement fail.
    await mkdir(session.draft);
    await textField(page).fill("unsaved answer");
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect(page.getByText(/Failed to save draft:.*failed to write draft/i)).toBeVisible();
    await confirmDiscard(page);
    await expect(page.getByRole("heading", { name: "Session cancelled. No answers were submitted." })).toBeVisible();
    expect(await session.closed).toEqual({ code: 130, signal: null });
    await expectNoOutput(session);
  });
});

test("losing the server reports the disconnect and preserves editable input", async ({ page, session }) => {
  await textField(page).fill("edited before disconnect");
  await expect(textField(page)).toHaveValue("edited before disconnect");
  session.kill();
  expect(await session.closed).toEqual({ code: null, signal: "SIGKILL" });
  await previewPane(page).getByRole("button", { name: "yaml", exact: true }).click();
  await expect(previewPane(page).getByText(/Lost connection to the schemaui server/)).toBeVisible();
  await expect(textField(page)).toHaveValue("edited before disconnect");
  await textField(page).fill("still editable");
  await expect(textField(page)).toHaveValue("still editable");
  expect(await page.pageErrors()).toEqual([]);
  await expectNoOutput(session);
});

test.describe("rich content", () => {
  test.use({ gallery: true });

  test("the option SVG expands on hover and returns focus after closing its viewer", async ({ page, session }) => {
    const mesh = page.getByRole("img", { name: "Mesh", exact: true });
    const choices = page.getByRole("region", { name: "Choices with figures" });
    const trigger = choices.locator('span[tabindex="0"]').filter({ has: mesh });
    const diagrams = mesh.locator("svg:visible");
    await expect(diagrams).toHaveCount(1);
    await trigger.hover();
    await expect(diagrams).toHaveCount(2);
    await trigger.click();
    const dialog = page.getByRole("dialog", { name: "Mesh" });
    await expect(dialog.getByRole("img", { name: "mermaid" }).locator("svg")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect(trigger).toBeFocused();

    await page.getByRole("button", { name: "Exit", exact: true }).click();
    const defaults = await readFile(join(root, "examples/rich-content-defaults.json"), "utf8");
    await expectWritten(session, JSON.parse(defaults));
  });
});
