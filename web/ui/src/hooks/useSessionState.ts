/**
 * Session State Management Hook
 *
 * Centralizes all session-related state using useReducer for predictable updates.
 */

import { useCallback, useReducer } from "react";
import type { ExitOutcome, JsonValue, SessionResponse } from "../types";

// ============================================
// State Types
// ============================================

export type SessionOperation = {
  kind: "saving" | "submitting" | "leaving";
  data: JsonValue;
};

type SessionPhase =
  | { kind: "open" | "confirming" }
  | SessionOperation
  | { kind: "ended"; outcome: ExitOutcome };

export interface SessionState {
  // Core data
  session: SessionResponse | null;
  data: JsonValue;

  // UI state
  selectedPointer: string;
  errors: Map<string, string>;

  // Status flags
  loading: boolean;
  dirty: boolean;
  phase: SessionPhase;

  // Preview
  formats: string[];
  previewFormat: string;
  previewPretty: boolean;
  previewPayload: string;
  previewError: string | null;

  // Dialogs
  showErrorsDialog: boolean;

  // Status message
  status: string;
}

// ============================================
// Actions
// ============================================

type Action =
  | {
    type: "INIT_SESSION";
    payload: {
      session: SessionResponse;
      data: JsonValue;
      formats: string[];
      pointer: string;
    };
  }
  | { type: "SET_ERRORS"; payload: Map<string, string> }
  | { type: "SET_SELECTED_POINTER"; payload: string }
  | { type: "SET_LOADING"; payload: boolean }
  | { type: "REQUEST_ACTION"; kind: SessionOperation["kind"] }
  | { type: "CONFIRM_LEAVE" }
  | { type: "REOPEN"; from: "confirming" | SessionOperation["kind"] }
  | { type: "END_SESSION"; outcome: ExitOutcome }
  | { type: "SET_PREVIEW_FORMAT"; payload: string }
  | { type: "SET_PREVIEW_PRETTY"; payload: boolean }
  | { type: "SET_PREVIEW_PAYLOAD"; payload: string }
  | { type: "SET_PREVIEW_ERROR"; payload: string | null }
  | { type: "SET_SHOW_ERRORS_DIALOG"; payload: boolean }
  | { type: "SET_STATUS"; payload: string }
  | { type: "MARK_SAVED" }
  | { type: "UPDATE_DATA_AND_DIRTY"; payload: JsonValue };

// ============================================
// Initial State
// ============================================

const initialState: SessionState = {
  session: null,
  data: {},
  selectedPointer: "",
  errors: new Map(),
  loading: true,
  dirty: false,
  phase: { kind: "open" },
  formats: ["json"],
  previewFormat: "json",
  previewPretty: true,
  previewPayload: "{}",
  previewError: null,
  showErrorsDialog: false,
  status: "Loading schema…",
};

// ============================================
// Reducer
// ============================================

function sessionReducer(state: SessionState, action: Action): SessionState {
  switch (action.type) {
    case "INIT_SESSION":
      return {
        ...state,
        session: action.payload.session,
        data: action.payload.data,
        formats: action.payload.formats,
        selectedPointer: action.payload.pointer,
        previewFormat: action.payload.formats.includes("json")
          ? "json"
          : action.payload.formats[0],
        previewError: null,
        loading: false,
        status: "Ready",
      };

    case "UPDATE_DATA_AND_DIRTY":
      return { ...state, data: action.payload, dirty: true };

    case "SET_ERRORS":
      return { ...state, errors: action.payload };

    case "SET_SELECTED_POINTER":
      return { ...state, selectedPointer: action.payload };

    case "SET_LOADING":
      return { ...state, loading: action.payload };

    case "REQUEST_ACTION":
      if (!state.session || state.phase.kind !== "open") return state;
      return {
        ...state,
        phase: action.kind === "leaving" && state.dirty
          ? { kind: "confirming" }
          : { kind: action.kind, data: state.data },
      };

    case "CONFIRM_LEAVE":
      if (state.phase.kind !== "confirming") return state;
      return { ...state, phase: { kind: "leaving", data: state.data } };

    case "REOPEN":
      if (state.phase.kind !== action.from) return state;
      return { ...state, phase: { kind: "open" } };

    case "END_SESSION":
      return { ...state, phase: { kind: "ended", outcome: action.outcome } };

    case "SET_PREVIEW_FORMAT":
      return { ...state, previewFormat: action.payload };

    case "SET_PREVIEW_PRETTY":
      return { ...state, previewPretty: action.payload };

    case "SET_PREVIEW_PAYLOAD":
      return { ...state, previewPayload: action.payload, previewError: null };

    case "SET_PREVIEW_ERROR":
      return { ...state, previewError: action.payload, previewPayload: "" };

    case "SET_SHOW_ERRORS_DIALOG":
      return { ...state, showErrorsDialog: action.payload };

    case "SET_STATUS":
      return { ...state, status: action.payload };

    case "MARK_SAVED":
      // The user can edit again while the server is writing this snapshot.
      if (state.phase.kind !== "saving") return state;
      return { ...state, dirty: state.data !== state.phase.data, phase: { kind: "open" } };

    default:
      return state;
  }
}

// ============================================
// Hook
// ============================================

export function useSessionState() {
  const [state, dispatch] = useReducer(sessionReducer, initialState);

  // Action creators
  const actions = {
    initSession: useCallback(
      (
        session: SessionResponse,
        data: JsonValue,
        formats: string[],
        pointer: string,
      ) => {
        dispatch({
          type: "INIT_SESSION",
          payload: { session, data, formats, pointer },
        });
      },
      [],
    ),

    updateDataAndDirty: useCallback((data: JsonValue) => {
      dispatch({ type: "UPDATE_DATA_AND_DIRTY", payload: data });
    }, []),

    setErrors: useCallback((errors: Map<string, string>) => {
      dispatch({ type: "SET_ERRORS", payload: errors });
    }, []),

    setSelectedPointer: useCallback((pointer: string) => {
      dispatch({ type: "SET_SELECTED_POINTER", payload: pointer });
    }, []),

    setLoading: useCallback((loading: boolean) => {
      dispatch({ type: "SET_LOADING", payload: loading });
    }, []),

    requestAction: useCallback((kind: SessionOperation["kind"]) => {
      dispatch({ type: "REQUEST_ACTION", kind });
    }, []),

    confirmLeave: useCallback(() => {
      dispatch({ type: "CONFIRM_LEAVE" });
    }, []),

    reopenForm: useCallback((from: "confirming" | SessionOperation["kind"]) => {
      dispatch({ type: "REOPEN", from });
    }, []),

    endSession: useCallback((outcome: ExitOutcome) => {
      dispatch({ type: "END_SESSION", outcome });
    }, []),

    setPreviewFormat: useCallback((format: string) => {
      dispatch({ type: "SET_PREVIEW_FORMAT", payload: format });
    }, []),

    setPreviewPretty: useCallback((pretty: boolean) => {
      dispatch({ type: "SET_PREVIEW_PRETTY", payload: pretty });
    }, []),

    setPreviewPayload: useCallback((payload: string) => {
      dispatch({ type: "SET_PREVIEW_PAYLOAD", payload: payload });
    }, []),

    setPreviewError: useCallback((error: string | null) => {
      dispatch({ type: "SET_PREVIEW_ERROR", payload: error });
    }, []),

    setShowErrorsDialog: useCallback((show: boolean) => {
      dispatch({ type: "SET_SHOW_ERRORS_DIALOG", payload: show });
    }, []),

    setStatus: useCallback((status: string) => {
      dispatch({ type: "SET_STATUS", payload: status });
    }, []),

    markSaved: useCallback(() => {
      dispatch({ type: "MARK_SAVED" });
    }, []),
  };

  return {
    state,
    actions,
  };
}
