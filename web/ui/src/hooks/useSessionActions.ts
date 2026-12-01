/**
 * Session Actions Hook
 *
 * Handles save, exit, validation, and preview logic.
 */

import { useCallback, useEffect, useEffectEvent, useRef } from "react";
import { toast } from "sonner";
import { LEAVE_DESCRIPTION, LEAVE_PLAYGROUND_DESCRIPTION, useI18n } from "../i18n";
import { httpTransport } from "../transport/httpTransport";
import type { SchemaUiTransport } from "../transport/types";
import type { JsonValue, UiAst } from "../types";
import { applyUiDefaults } from "../ui-ast";
import { downloadTextFile } from "../utils/downloadFile";
import { deepClone, setPointerValue } from "../utils/jsonPointer";
import { errorMessage } from "../utils/requestError";
import type { SessionOperation, useSessionState } from "./useSessionState";
import { staticSession } from "../generated/session";

type SessionStateHook = ReturnType<typeof useSessionState>;

interface UseSessionActionsOptions {
  state: SessionStateHook["state"];
  actions: SessionStateHook["actions"];
  /** Where the schema pipeline actually runs. Defaults to the HTTP session
   * this hook was written for; the Playground passes a wasm-backed one. */
  transport?: SchemaUiTransport;
}

export function useSessionActions(
  { state, actions, transport = httpTransport }: UseSessionActionsOptions,
) {
  const { t } = useI18n();
  const leaveDescription = t(transport.kind === "wasm" ? LEAVE_PLAYGROUND_DESCRIPTION : LEAVE_DESCRIPTION);
  const validationSeq = useRef(0);
  const previewSeq = useRef(0);
  const draftKeyRef = useRef("");

  // ============================================
  // localStorage Helpers
  // ============================================

  const saveToLocalStorage = useCallback((data: JsonValue) => {
    if (!draftKeyRef.current) return;
    try {
      localStorage.setItem(draftKeyRef.current, JSON.stringify(data));
    } catch (err) {
      console.error("Failed to save to localStorage", err);
    }
  }, []);

  const clearLocalStorage = useCallback(() => {
    if (!draftKeyRef.current) return;
    try {
      localStorage.removeItem(draftKeyRef.current);
    } catch (err) {
      console.error("Failed to clear localStorage", err);
    }
  }, []);

  // ============================================
  // Validation & Preview
  // ============================================

  const runValidation = useCallback(
    async (data: JsonValue): Promise<Map<string, string> | null> => {
      const seq = ++validationSeq.current;
      try {
        const result = await transport.validate(data);
        if (seq !== validationSeq.current) return null;
        const errors = new Map<string, string>();
        result.errors?.forEach((err) =>
          errors.set(err.pointer || "", err.message)
        );
        actions.setErrors(errors);
        return errors;
      } catch (error) {
        console.error("Validation failed", error);
        return null;
      }
    },
    [actions, transport],
  );

  const updatePreview = useCallback(
    async (data: JsonValue, pretty: boolean, format: string) => {
      const seq = ++previewSeq.current;
      try {
        const result = await transport.preview(data, format, pretty);
        if (seq !== previewSeq.current) return;
        actions.setPreviewPayload(result.payload);
      } catch (error) {
        if (seq !== previewSeq.current) return;
        const message = errorMessage(error, "Preview failed");
        console.error("Preview failed", error);
        actions.setPreviewError(message);
      }
    },
    [actions, transport],
  );

  // ============================================
  // Initialize Session
  // ============================================

  const initializeSession = useCallback(async () => {
    try {
      const payload = staticSession ?? await transport.bootstrap();

      draftKeyRef.current = draftStorageKey(payload.ui_ast);

      // Inject user theme stylesheet when the backend offers one.
      // A <link> is idempotent-safe: if the element already exists we skip it,
      // so hot-reloading the hook does not pile up duplicate stylesheets.
      if (payload.capabilities?.includes("theme")) {
        const THEME_LINK_ID = "schemaui-user-theme";
        if (!document.getElementById(THEME_LINK_ID)) {
          const link = document.createElement("link");
          link.id = THEME_LINK_ID;
          link.rel = "stylesheet";
          link.href = "/api/v1/theme.css";
          document.head.appendChild(link);
        }
      }

      // Two independent draft layers:
      //   1. Backend draft (draft_restored=true): the server already merged it
      //      into payload.data. We just show the user a banner.
      //   2. Browser localStorage: a crash-recovery layer written on every
      //      keystroke, cleared only on a successful commit exit. Preferred
      //      over the backend draft because it is more recent.
      let effectiveData: JsonValue = payload.data || {};

      if (payload.draft_restored) {
        toast.info("Draft restored from previous session", { duration: 6000 });
      }

      try {
        const stored = localStorage.getItem(draftKeyRef.current);
        if (stored) {
          effectiveData = JSON.parse(stored) as JsonValue;
          toast.info("Unsaved changes restored from browser storage", { duration: 4000 });
        }
      } catch (err) {
        console.error("Failed to restore from localStorage", err);
      }

      const withDefaults = applyUiDefaults(payload.ui_ast, effectiveData);

      const formats = payload.formats?.length ? payload.formats : ["json"];

      // Land on the virtual root, so the first thing on screen is the whole
      // document rather than whichever section happened to be declared first.
      // Every section is reachable from there in one scroll, and the tabs are
      // there for anyone who would rather narrow it down.
      actions.initSession(payload, withDefaults, formats, ROOT_POINTER);

      // Run initial validation and preview
      await Promise.all([
        runValidation(withDefaults),
        updatePreview(
          withDefaults,
          true,
          formats.includes("json") ? "json" : formats[0],
        ),
      ]);
    } catch (error) {
      console.error("Failed to load session", error);
      actions.setStatus("Failed to load session");
      actions.setLoading(false);
    }
  }, [actions, runValidation, updatePreview, transport]);

  // ============================================
  // Handle Data Change
  // ============================================

  const handleChange = useCallback((pointer: string, value: JsonValue) => {
    const newData = setPointerValue(state.data, pointer, deepClone(value));
    actions.updateDataAndDirty(newData);
    saveToLocalStorage(newData);
    runValidation(newData);
    updatePreview(newData, state.previewPretty, state.previewFormat);
  }, [
    state.data,
    state.previewPretty,
    state.previewFormat,
    actions,
    saveToLocalStorage,
    runValidation,
    updatePreview,
  ]);

  // ============================================
  // Run the operation accepted by the reducer. All input paths, including
  // keyboard shortcuts and previously displayed toasts, go through that reducer.
  // ============================================

  const runOperation = useEffectEvent(async ({ kind, data }: SessionOperation) => {
    if (kind !== "leaving") {
      const errors = await runValidation(data);
      if (!errors || errors.size > 0) {
        actions.reopenForm(kind);
        if (!errors) {
          toast.error(t("Could not validate the form. Try again."));
        } else if (kind === "saving") {
          toast.error(
            t(errors.size === 1
              ? "Fix the validation error before saving."
              : "Fix {count} validation errors before saving.", { count: errors.size }),
            {
              duration: 5000,
              action: { label: t("View Errors"), onClick: () => actions.setShowErrorsDialog(true) },
            },
          );
          actions.setShowErrorsDialog(true);
        } else {
          toast.warning(t("Fix the validation errors to submit your current answers."), {
            description: leaveDescription,
            duration: 10000,
            action: { label: t("Exit without saving"), onClick: () => actions.requestAction("leaving") },
          });
        }
        return;
      }
    }

    try {
      if (kind === "saving") {
        await transport.save(data);
        actions.markSaved();
        toast.success(t(transport.kind === "wasm"
          ? "Kept in this browser only — there is no server to save to"
          : "Draft saved"));
        return;
      }

      const outcome = await transport.exit(data, kind === "submitting");
      if (outcome === "cancelled") {
        actions.endSession(outcome);
        toast.info(t("Session cancelled. No answers were submitted."));
        return;
      }

      let message;
      if (kind === "leaving") {
        message = t("Last saved answers submitted.");
      } else if (transport.kind === "wasm") {
        const format = state.previewFormat || "json";
        downloadTextFile(`document.${format}`, state.previewPayload, previewMimeType(format));
        message = t("Document downloaded");
      } else {
        message = t("Session ended successfully");
      }
      clearLocalStorage();
      actions.endSession(outcome);
      toast.success(message);
    } catch (error) {
      actions.reopenForm(kind);
      if (kind === "saving") {
        toast.error(t("Failed to save draft: {reason}", { reason: t(errorMessage(error, "Unknown error")) }));
      } else {
        toast.error(t("Failed to exit session"));
      }
    }
  });

  const phase = state.phase;
  useEffect(() => {
    if (phase.kind === "saving" || phase.kind === "submitting" || phase.kind === "leaving") {
      void runOperation(phase);
    }
  }, [phase]);

  // ============================================
  // Handle Preview Format/Pretty Change
  // ============================================

  const handlePreviewFormatChange = useCallback((format: string) => {
    actions.setPreviewFormat(format);
    return updatePreview(state.data, state.previewPretty, format);
  }, [state.data, state.previewPretty, actions, updatePreview]);

  const handlePreviewPrettyChange = useCallback((pretty: boolean) => {
    actions.setPreviewPretty(pretty);
    updatePreview(state.data, pretty, state.previewFormat);
  }, [state.data, state.previewFormat, actions, updatePreview]);

  // ============================================
  // Keyboard Shortcuts
  // ============================================

  const { requestAction } = actions;
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "s") {
        event.preventDefault();
        requestAction("saving");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [requestAction]);

  return {
    initializeSession,
    handleChange,
    leaveDescription,
    handlePreviewFormatChange,
    handlePreviewPrettyChange,
  };
}

// ============================================
// Helpers
// ============================================

/**
 * localStorage key for this session's unsaved draft.
 *
 * Keyed by the UI AST rather than the title. Titles are human-facing and
 * routinely non-ASCII, and any slug that keeps only `\w` characters strips
 * them entirely, so every distinct form whose title shares a digit ("… 第 1
 * 轮：…") collapses onto one key and restores another form's draft. The AST is
 * what actually identifies the form.
 */
function draftStorageKey(ast: UiAst | null | undefined): string {
  return `schemaui-draft-${fnv1a64(JSON.stringify(ast ?? null))}`;
}

const FNV_OFFSET = 0x811c9dc5;
const FNV_PRIME = 0x01000193;

/** Two independently seeded FNV-1a lanes, joined into a 64-bit hex digest. */
function fnv1a64(text: string): string {
  let low = FNV_OFFSET;
  let high = FNV_OFFSET ^ text.length;
  for (let i = 0; i < text.length; i += 1) {
    const code = text.charCodeAt(i);
    low = Math.imul(low ^ code, FNV_PRIME);
    high = Math.imul(high ^ code, FNV_PRIME) ^ i;
  }
  return (low >>> 0).toString(16).padStart(8, "0")
    + (high >>> 0).toString(16).padStart(8, "0");
}

/**
 * The virtual root of the document.
 *
 * An empty JSON Pointer addresses the document itself, which is exactly what
 * the root view shows: every section, in order. It is a real selection, not a
 * "nothing selected" sentinel — that is why it is spelled out here rather than
 * left as a bare `""` at the call site.
 */
const ROOT_POINTER = "";

const PREVIEW_MIME_TYPES: Record<string, string> = {
  json: "application/json",
  yaml: "application/yaml",
  toml: "application/toml",
};

function previewMimeType(format: string): string {
  return PREVIEW_MIME_TYPES[format] ?? "text/plain";
}
