import { nodeDefaults } from "./constants/astDefaults";
import { useEffect, useMemo, useState } from "react";
import { AppHeader } from "./components/AppHeader";
import { FormEditor } from "./components/editor/FormEditor";
import { PreviewPaneWithToggle } from "./components/PreviewPaneWithToggle";
import { MobilePanelSwitch, type MobilePanelView } from "./components/MobilePanelSwitch";
import { SessionNotice } from "./components/SessionNotice";
import { StatusBar } from "./components/StatusBar";
import { TreeView } from "./components/TreeView";
import { LayoutExplorer } from "./components/LayoutExplorer";
import { OverlayProvider } from "./components/Overlay";
import { RichAssetsProvider } from "./components/rich/RichAssetsProvider";
import { HoverPreviewProvider } from "./components/rich/HoverPreviewLayer";
import { EditorRuntimeProvider } from "./components/rich/EditorRuntime";
import { ExitGuardDialog } from "./components/ExitGuardDialog";
import { ValidationErrorsDialog } from "./components/ValidationErrorsDialog";
import { Panel, PanelHeader } from "./components/Panel";
import { SegmentedControl } from "./components/SegmentedControl";
import type { UiNode } from "./types";
import { useI18n } from "./i18n";
import {
  findNodeByPointer,
  resolveNavigablePointer,
} from "./utils/nodeLookup";
import { useResizableColumns } from "./hooks/useResizableColumns";
import { pruneHiddenNodes } from "./utils/visibility";
import { useSessionState } from "./hooks/useSessionState";
import { useSessionActions } from "./hooks/useSessionActions";
import { useMediaQuery } from "./hooks/useMediaQuery";
import { useCountdown } from "./hooks/useCountdown";
import { httpTransport } from "./transport/httpTransport";
import type { SchemaUiTransport } from "./transport/types";
import { cn } from "@/lib/utils";
import {
  ChevronLeft,
  ChevronRight,
  ListTree,
  TimerOff,
  TriangleAlert,
} from "lucide-react";

/**
 * What the whole-document entry is called, in the tab band and the tree.
 *
 * A fixed word rather than the document's title: the title is a sentence
 * ("Service rollout") that reads as a heading, and a tab needs a label. It also
 * must not come from `layout.roots[0].title` — that is the *first section*, so
 * using it labelled the root tab with the name of one of its own children.
 *
 * Resolved through `t` at the call sites (not a module constant) so the word
 * follows the locale.
 */
const ROOT_LABEL_KEY = "General";

interface AppProps {
  /** Where the schema pipeline runs. Defaults to the HTTP session this app
   * was built for; the Playground passes a wasm-backed transport instead. */
  transport?: SchemaUiTransport;
  /** Playground only: returns to the paste screen with what was typed there
   * still in it. Absent for an HTTP session, which has nothing to go back to
   * — see `AppHeader`'s doc comment on the same prop. */
  onBack?: () => void;
}

export default function App({ transport = httpTransport, onBack }: AppProps = {}) {
  const { t } = useI18n();
  const rootLabel = t(ROOT_LABEL_KEY);
  const { state, actions } = useSessionState();
  const { sizes, startDrag, isDragging } = useResizableColumns({ nav: 280, preview: 380 });

  const {
    initializeSession,
    handleChange,
    leaveDescription,
    handlePreviewFormatChange,
    handlePreviewPrettyChange,
  } = useSessionActions({ state, actions, transport });

  const [navMode, setNavMode] = useState<"schema" | "layout">("schema");
  const isDesktop = useMediaQuery("(min-width: 1024px)");
  const [mobileView, setMobileView] = useState<MobilePanelView>("editor");
  const [navCollapsed, setNavCollapsed] = useState(false);
  // Below ~1150px the editor is the column that loses when the preview is open:
  // measured against the widest label in the demo schema, the editor needs about
  // 440px before select labels start clipping (at 1024px it gets 356px and three
  // of five clip; at 1100px it gets 432px and none do). 1152 leaves a margin for
  // longer labels. Below that the preview starts folded — still one click away
  // in its own rail, and the user can widen it if they disagree.
  // Seeded once, deliberately not kept in sync: re-collapsing on every resize
  // would fight someone who just opened it.
  const [previewCollapsed, setPreviewCollapsed] = useState(
    () =>
      typeof window !== "undefined" &&
      !window.matchMedia("(min-width: 1152px)").matches,
  );

  // Initialize session on mount (empty deps to run only once)
  useEffect(() => {
    initializeSession();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Destructure state for easier access
  const {
    session,
    data,
    loading,
    dirty,
    phase,
    selectedPointer,
    errors,
    formats,
    previewFormat,
    previewPretty,
    previewPayload,
    previewError,
    showErrorsDialog,
    status,
  } = state;

  const saving = phase.kind === "saving";
  const exiting = phase.kind === "submitting" || phase.kind === "leaving";

  // Visibility is derived, not stored: pruning once here keeps the tree, the
  // layout explorer and the editor in agreement about what the form shows.
  const uiAst = useMemo(
    () => pruneHiddenNodes(session?.ui_ast, data),
    [session?.ui_ast, data],
  );

  const roots = useMemo(() => uiAst?.roots ?? [], [uiAst]);

  const selectedNode = useMemo<UiNode | undefined>(() => {
    if (!state.selectedPointer) {
      if (roots.length === 0) return undefined;
      return {
        ...nodeDefaults,
        pointer: "",
        title: rootLabel,
        description: null,
        required: false,
        default_value: null,
        kind: { type: "object", children: roots, required: [] },
      };
    }
    return findNodeByPointer(roots, state.selectedPointer);
  }, [roots, state.selectedPointer, rootLabel]);

  const hasLayout = !!(session?.layout && session.layout.roots.length > 0);
  const focusLabel = selectedNode
    ? (selectedNode.title?.trim() || selectedNode.pointer)
    : (selectedPointer || undefined);

  // Ticks against the duration the backend handed out. Reaching zero is a
  // terminal state: the server has already stopped answering, so there is
  // nothing left to save to and no point offering the form.
  const secondsLeft = useCountdown(session?.expires_in_ms);
  const timedOut = secondsLeft === 0;

  if (loading) {
    return (
      <div className="flex h-screen items-center justify-center bg-background text-foreground">
        <div className="text-center space-y-2">
          <div className="h-8 w-8 mx-auto animate-spin rounded-full border-2 border-primary border-t-transparent" />
          <p className="text-sm text-muted-foreground">{t("Loading session…")}</p>
        </div>
      </div>
    );
  }

  // Checked before the countdown: saving at the last second closes the session
  // legitimately, and that success must not be relabelled as a timeout.
  if (phase.kind === "ended") {
    return (
      <SessionNotice
        icon={phase.outcome === "completed" && <span className="text-4xl">✓</span>}
        title={t(phase.outcome === "cancelled" ? "Session cancelled. No answers were submitted." : "Session Ended")}
        message={t("You can close this browser tab.")}
      />
    );
  }

  if (timedOut) {
    return (
      <SessionNotice
        icon={<TimerOff className="h-9 w-9 text-rose-500" aria-hidden="true" />}
        title={t("Session Timed Out")}
        message={t(
          "This session closed itself when its deadline passed, so nothing was saved. Ask whoever started it to run it again.",
        )}
      />
    );
  }

  if (!session) {
    return (
      <SessionNotice
        icon={
          <TriangleAlert className="h-9 w-9 text-amber-500" aria-hidden="true" />
        }
        title={t("Session Unavailable")}
        message={t(
          "This session is no longer being served. It may have timed out or already been closed — ask whoever started it to run it again.",
        )}
      />
    );
  }

  return (
    // RichAssets wraps Overlay: the fullscreen viewer renders through the
    // Overlay's own subtree, and context flows with the React tree, not the
    // DOM — a provider outside Overlay is invisible to the viewer.
    <RichAssetsProvider assets={session.rich}>
      <OverlayProvider>
        <EditorRuntimeProvider
          transport={transport}
          capabilities={session.capabilities}
        >
          <HoverPreviewProvider>
          <div className="app-shell flex h-screen flex-col">
            <AppHeader
              title={session?.title}
              description={session?.description}
              saving={saving}
              exiting={exiting}
              secondsLeft={secondsLeft}
              onSave={() => actions.requestAction("saving")}
              onExit={() => actions.requestAction("submitting")}
              onLeave={() => actions.requestAction("leaving")}
              exitLabel={transport.kind === "wasm" ? t("Export") : t("Exit")}
              exitingLabel={transport.kind === "wasm" ? t("Exporting…") : t("Exiting…")}
              onBack={onBack}
            />
            <div className="app-panel-muted flex flex-1 flex-col overflow-hidden border-y border-theme lg:flex-row">
              {!isDesktop && (
                <MobilePanelSwitch
                  value={mobileView}
                  onChange={setMobileView}
                />
              )}
              {/* Navigation Panel */}
              <Panel
                as="aside"
                className={cn(
                  "lg:flex lg:border-r border-theme",
                  !isDragging && "transition-[width] duration-150",
                  !isDesktop && mobileView === "nav" && "flex flex-1 border-b",
                  !isDesktop && mobileView !== "nav" && "hidden",
                  isDesktop && navCollapsed && "!w-10 overflow-hidden",
                )}
                style={isDesktop && !navCollapsed ? { width: sizes.nav } : undefined}
              >
                <PanelHeader
                  icon={<ListTree className="h-3.5 w-3.5" />}
                  // No text label: this panel is the narrowest column, and
                  // "Navigation" was being clipped to "NAVIGA…" by the Schema/Layout
                  // switch sitting next to it. The icon and the tree below say the
                  // same thing without the collision.
                  actions={
                    <div className="flex items-center gap-1">
                      {(!isDesktop || !navCollapsed) && hasLayout && (
                        <SegmentedControl<"schema" | "layout">
                          value={navMode}
                          onChange={(v) => setNavMode(v)}
                          options={[
                            { id: "schema", label: t("Schema") },
                            { id: "layout", label: t("Layout") },
                          ]}
                        />
                      )}
                      {isDesktop && (
                        <button
                          type="button"
                          onClick={() => setNavCollapsed((v) => !v)}
                          aria-label={navCollapsed ? t("Expand navigation") : t("Collapse navigation")}
                          className="flex items-center justify-center rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground transition-colors"
                        >
                          {navCollapsed
                            ? <ChevronRight className="h-3.5 w-3.5" />
                            : <ChevronLeft className="h-3.5 w-3.5" />}
                        </button>
                      )}
                    </div>
                  }
                />
                {/* Show content when: on mobile (always), or on desktop when not collapsed */}
                {(!isDesktop || !navCollapsed) && (
                  <>
                    {(!hasLayout || navMode === "schema") && (
                      <TreeView
                        ast={uiAst}
                        selectedPointer={selectedPointer}
                        errors={errors}
                        rootLabel={rootLabel}
                        onSelect={(pointer) => {
                          actions.setSelectedPointer(pointer);
                          if (!isDesktop) setMobileView("editor");
                        }}
                      />
                    )}
                    {hasLayout && navMode === "layout" && (
                      <div className="flex-1 min-h-0 px-1 pb-2">
                        <LayoutExplorer
                          layout={session.layout}
                          ast={uiAst}
                          selectedPointer={selectedPointer}
                          rootLabel={rootLabel}
                          onSelect={(pointer) => {
                            actions.setSelectedPointer(pointer);
                            if (!isDesktop) setMobileView("editor");
                          }}
                        />
                      </div>
                    )}
                  </>
                )}
              </Panel>
              {/* Resizer */}
              <div
                className="app-resizer hidden lg:block"
                onPointerDown={(event) => startDrag(event, "nav")}
              />
              {/* Main Editor Panel */}
              <Panel
                as="main"
                className={cn(
                  "lg:flex lg:flex-1",
                  !isDesktop && mobileView === "editor" && "flex flex-1",
                  !isDesktop && mobileView !== "editor" && "hidden",
                )}
              >
                <FormEditor
                  roots={roots}
                  rootLabel={rootLabel}
                  selectedPointer={selectedPointer}
                  selectedNode={selectedNode}
                  onSelect={actions.setSelectedPointer}
                  data={data}
                  errors={errors}
                  onChange={handleChange}
                />
              </Panel>
              {/* Resizer */}
              <div
                className="app-resizer hidden lg:block"
                onPointerDown={(event) => startDrag(event, "preview")}
              />
              {/* Preview Panel — outer Panel provided by PreviewPane internally */}
              <PreviewPaneWithToggle
                collapsed={previewCollapsed}
                onToggle={() => setPreviewCollapsed((v) => !v)}
                isDesktop={isDesktop}
                isDragging={isDragging}
                mobileVisible={!isDesktop && mobileView === "preview"}
                previewWidth={sizes.preview}
                formats={formats}
                format={previewFormat}
                onFormatChange={handlePreviewFormatChange}
                pretty={previewPretty}
                onPrettyChange={handlePreviewPrettyChange}
                payload={previewPayload}
                error={previewError}
              />
            </div>
            <StatusBar
              status={status}
              dirty={dirty}
              validating={false}
              saving={saving}
              exiting={exiting}
              errorCount={errors.size}
              focusLabel={focusLabel}
              onErrorsClick={errors.size > 0
                ? () => actions.setShowErrorsDialog(true)
                : undefined}
            />
            <ExitGuardDialog
              open={phase.kind === "confirming"}
              description={leaveDescription}
              onDismiss={() => actions.reopenForm("confirming")}
              onLeave={actions.confirmLeave}
            />
            <ValidationErrorsDialog
              open={showErrorsDialog}
              onOpenChange={actions.setShowErrorsDialog}
              errors={errors}
              onNavigateToError={(pointer) =>
                actions.setSelectedPointer(resolveNavigablePointer(roots, pointer))}
            />
          </div>
          </HoverPreviewProvider>
        </EditorRuntimeProvider>
      </OverlayProvider>
    </RichAssetsProvider>
  );
}
