import type { ComponentProps } from "react";
import { ChevronLeft } from "lucide-react";
import { cn } from "@/lib/utils";
import { useI18n } from "../i18n";
import { PreviewPane } from "./PreviewPane";

interface PreviewPaneWithToggleProps
  extends Omit<ComponentProps<typeof PreviewPane>, "loading" | "onToggleCollapse"> {
  collapsed: boolean;
  onToggle: () => void;
  isDesktop: boolean;
  isDragging: boolean;
  mobileVisible: boolean;
  previewWidth: number;
}

export function PreviewPaneWithToggle({
  collapsed,
  onToggle,
  isDesktop,
  isDragging,
  mobileVisible,
  previewWidth,
  ...previewProps
}: PreviewPaneWithToggleProps) {
  const { t } = useI18n();
  if (!isDesktop) {
    // On mobile: show/hide via className, no collapse toggle
    if (!mobileVisible) return null;
    return (
      <section className="flex flex-1 flex-col overflow-hidden border-t border-theme">
        <PreviewPane {...previewProps} loading={false} />
      </section>
    );
  }

  return (
    <section
      className={cn(
        "lg:flex lg:h-full lg:border-l border-theme flex flex-col overflow-hidden",
        !isDragging && "transition-[width] duration-150",
        collapsed && "!w-10",
      )}
      style={!collapsed ? { width: previewWidth } : undefined}
    >
      {collapsed
        ? (
          <div className="flex h-full flex-col items-center pt-3">
            <button
              type="button"
              onClick={onToggle}
              aria-label={t("Expand preview")}
              className="flex flex-col items-center gap-1.5 rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground transition-colors"
            >
              <ChevronLeft className="h-3.5 w-3.5" />
            </button>
          </div>
        )
        : <PreviewPane {...previewProps} loading={false} onToggleCollapse={onToggle} />}
    </section>
  );
}
