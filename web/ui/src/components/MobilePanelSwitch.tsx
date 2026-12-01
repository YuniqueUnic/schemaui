import { useI18n } from "../i18n";
import { SegmentedControl } from "./SegmentedControl";

export type MobilePanelView = "nav" | "editor" | "preview";

interface MobilePanelSwitchProps {
  value: MobilePanelView;
  onChange(value: MobilePanelView): void;
}

export function MobilePanelSwitch({ value, onChange }: MobilePanelSwitchProps) {
  const { t } = useI18n();
  return (
    <div className="app-panel-header justify-center border-b border-theme bg-background/80 px-2 backdrop-blur lg:hidden">
      <SegmentedControl<MobilePanelView>
        value={value}
        onChange={onChange}
        size="md"
        options={[
          { id: "nav", label: t("Nav") },
          { id: "editor", label: t("Editor") },
          { id: "preview", label: t("Preview") },
        ]}
      />
    </div>
  );
}
