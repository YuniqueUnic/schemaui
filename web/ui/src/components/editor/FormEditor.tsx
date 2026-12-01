import { FileText } from "lucide-react";
import { cn } from "@/lib/utils";
import { useI18n } from "../../i18n";
import type { JsonValue, UiNode } from "../../types";
import { getPointerValue } from "../../utils/jsonPointer";
import { NodeRenderer, RequiredTag } from "../NodeRenderer";
import { RichSurface } from "../rich/RichSurface";

interface EditorFieldsProps {
  data: JsonValue;
  errors: Map<string, string>;
  onChange: (pointer: string, value: JsonValue) => void;
}

interface FormEditorProps extends EditorFieldsProps {
  roots: UiNode[];
  rootLabel: string;
  selectedPointer: string;
  selectedNode: UiNode | undefined;
  onSelect(pointer: string): void;
}

export function FormEditor({
  roots,
  rootLabel,
  selectedPointer,
  selectedNode,
  onSelect,
  data,
  errors,
  onChange,
}: FormEditorProps) {
  return (
    <div className="flex flex-1 flex-col overflow-hidden">
      <SectionTabs
        roots={roots}
        rootLabel={rootLabel}
        selectedPointer={selectedPointer}
        onSelect={onSelect}
      />
      <div className="flex-1 min-h-0 overflow-y-auto [scrollbar-gutter:stable_both-edges]">
        <div className="mx-auto w-full max-w-3xl px-4 py-5 md:px-6">
          {selectedNode
            ? (
              <>
                <EditorHeading
                  node={selectedNode}
                  isRoot={roots.some((root) =>
                    root.pointer === selectedNode.pointer
                  )}
                />
                {/* The virtual root has no fields of its own — it is
                    every section at once, so each one is rendered with
                    the heading the tabs would otherwise have carried. */}
                {!selectedNode.pointer && roots.length > 0
                  ? (
                    <GeneralView
                      roots={roots}
                      data={data}
                      errors={errors}
                      onChange={onChange}
                    />
                  )
                  : (
                    <EditorBody
                      node={selectedNode}
                      data={data}
                      errors={errors}
                      onChange={onChange}
                    />
                  )}
              </>
            )
            : (
              <div className="flex h-full items-center justify-center py-16">
                <div className="text-center text-muted-foreground">
                  <FileText className="mx-auto mb-2 h-8 w-8 opacity-40" />
                  <p className="text-sm">
                    Select a node to start editing
                  </p>
                </div>
              </div>
            )}
        </div>
      </div>
    </div>
  );
}

/**
 * The editor's one navigation band: "General", then the top-level sections, as
 * underlined tabs.
 *
 * It used to be two rows of pill chips — one per level of the path — plus a
 * breadcrumb and a section heading, which named the same section up to four
 * times. One stable row is enough: it answers "which part of the form am I in",
 * and the tree on the left remains the full hierarchy.
 *
 * "General" is the whole document on one page, which is also where the session
 * opens. Without it there was no way back to that view once a section had been
 * picked, so browsing the form meant visiting every section in turn.
 */
function SectionTabs({
  roots,
  rootLabel,
  selectedPointer,
  onSelect,
}: {
  roots: UiNode[];
  rootLabel: string;
  selectedPointer?: string;
  onSelect(pointer: string): void;
}) {
  const { t } = useI18n();
  if (roots.length === 0) return null;

  const activePointer = roots.find(
    (root) =>
      selectedPointer === root.pointer ||
      selectedPointer?.startsWith(`${root.pointer}/`),
  )?.pointer;

  const tabs = [
    { pointer: "", label: rootLabel },
    ...roots.map((root) => ({ pointer: root.pointer, label: nodeLabel(root, t) })),
  ];

  // One section already is the whole document, so a band of tabs would offer
  // two names for the same page. The strip still exists and is still the same
  // height — a column whose header vanished would break the alignment the
  // other two share — but it carries the name instead of a control.
  const showTabs = roots.length >= 2;
  const stripClass =
    "app-panel-header shrink-0 border-b border-theme px-4 md:px-6";

  if (!showTabs) {
    return (
      <div className={stripClass}>
        <div className="mx-auto flex h-full w-full max-w-3xl items-center">
          <span className="text-xs font-medium text-foreground">
            {nodeLabel(roots[0], t)}
          </span>
        </div>
      </div>
    );
  }

  return (
    <nav aria-label="Sections" className={stripClass}>
      {/* `items-stretch` plus a full-height button puts each tab's underline on
          the strip's bottom edge, which is what makes the band read as one
          row rather than as buttons floating inside a box. */}
      <div className="mx-auto flex h-full w-full max-w-3xl items-stretch gap-1 overflow-x-auto">
        {tabs.map((tab) => {
          const active = tab.pointer === ""
            ? !selectedPointer
            : tab.pointer === activePointer;
          return (
            <button
              key={tab.pointer || "__general"}
              type="button"
              onClick={() => onSelect(tab.pointer)}
              aria-current={active ? "true" : undefined}
              className={cn(
                "flex shrink-0 items-center whitespace-nowrap border-b-2 px-2.5 text-xs transition-colors",
                active
                  ? "border-primary font-medium text-foreground"
                  : "border-transparent text-muted-foreground hover:border-theme-strong hover:text-foreground",
              )}
            >
              {tab.label}
            </button>
          );
        })}
      </div>
    </nav>
  );
}

/**
 * The heading for whatever is selected: title, required marker, description.
 *
 * A root section is already named by the tab above it, so its title is
 * suppressed here — printing the same words one line apart was the last of the
 * four places this screen used to name the same thing. Its description stays,
 * because that is the part the tab cannot carry.
 *
 * A titleless node falls back to its pointer, rendered in mono so it reads as a
 * machine name rather than a title someone wrote.
 */
function EditorHeading({ node, isRoot }: { node: UiNode; isRoot: boolean }) {
  const { t } = useI18n();
  const title = node.title?.trim();
  const description = node.description?.trim();
  const content = node.content;

  // The virtual root has no pointer of its own, so its heading would only
  // restate the session title in the header above; it earns one only when it
  // has something of its own to say.
  if (!node.pointer && !description && !content) return null;

  const showTitle = !isRoot && Boolean(title || node.pointer);
  if (!showTitle && !description && !content) return null;

  return (
    <header className="mb-4">
      {showTitle && (
        <div className="flex items-center gap-2">
          <h2
            className={cn(
              "text-[15px] font-semibold tracking-tight",
              title ? "text-foreground" : "font-mono text-sm text-muted-foreground",
            )}
          >
            {title || node.pointer}
          </h2>
          {node.required && <RequiredTag />}
        </div>
      )}
      {description && (
        <p
          className={cn(
            "max-w-[68ch] text-xs leading-relaxed text-muted-foreground",
            showTitle && "mt-1",
          )}
        >
          {description}
        </p>
      )}
      {content && (
        <div className={cn((showTitle || description) && "mt-2.5")}>
          <RichSurface
            content={content}
            variant="block"
            title={nodeLabel(node, t)}
          />
        </div>
      )}
    </header>
  );
}

function EditorBody({
  node,
  data,
  errors,
  onChange,
}: EditorFieldsProps & { node: UiNode }) {
  // One card style for every field. A solid surface on the muted panel is what
  // makes the divisions legible; the old translucent fill plus drop shadow made
  // the cards read as floating chips rather than a list.
  const card =
    "rounded-lg border border-theme bg-card px-4 py-3.5 transition-colors hover:border-theme-strong";

  if (node.kind.type === "object") {
    return (
      <div className="space-y-2.5">
        {(node.kind.children ?? []).map((child) => (
          <div key={child.pointer} className={card}>
            <NodeRenderer
              node={child}
              value={getPointerValue(data, child.pointer)}
              errors={errors}
              onChange={onChange}
            />
          </div>
        ))}
      </div>
    );
  }
  return (
    <div className={card}>
      <NodeRenderer
        node={node}
        value={getPointerValue(data, node.pointer)}
        errors={errors}
        onChange={onChange}
        hideHeader
      />
    </div>
  );
}

/**
 * Every section on one page, in document order.
 *
 * This is what the "General" tab and the tree's root row show. Each section
 * keeps its own heading and its own card list, so the page still reads as
 * sections rather than as one undifferentiated column of fields — the point is
 * to remove the need to *navigate*, not to remove the structure.
 *
 * Rendered through the same `EditorBody` the single-section view uses, so the
 * two cannot drift apart in spacing or card treatment.
 */
function GeneralView({
  roots,
  data,
  errors,
  onChange,
}: EditorFieldsProps & { roots: UiNode[] }) {
  const { t } = useI18n();
  return (
    <div className="space-y-8">
      {roots.map((root) => (
        <section key={root.pointer} aria-labelledby={`section-${root.pointer}`}>
          <h2
            id={`section-${root.pointer}`}
            className="mb-2 flex items-center gap-2 text-[13px] font-semibold tracking-tight text-foreground"
          >
            {nodeLabel(root, t)}
            {root.required && <RequiredTag />}
          </h2>
          {root.description && (
            <p className="mb-2.5 max-w-[68ch] text-xs leading-relaxed text-muted-foreground">
              {root.description}
            </p>
          )}
          {root.content && (
            <div className="mb-3">
              <RichSurface
                content={root.content}
                variant="block"
                title={nodeLabel(root, t)}
              />
            </div>
          )}
          <EditorBody
            node={root}
            data={data}
            errors={errors}
            onChange={onChange}
          />
        </section>
      ))}
    </div>
  );
}

function nodeLabel(node: UiNode, t: (key: string) => string = (key) => key): string {
  const title = node.title?.trim();
  if (title) return title;
  const segment = lastPointerSegment(node.pointer);
  return segment ?? node.pointer ?? t("(root)");
}

function lastPointerSegment(pointer: string): string | undefined {
  if (!pointer || pointer === "/") return undefined;
  const segments = pointer.split("/").filter(Boolean);
  return segments[segments.length - 1]?.replace(/~1/g, "/").replace(/~0/g, "~");
}
