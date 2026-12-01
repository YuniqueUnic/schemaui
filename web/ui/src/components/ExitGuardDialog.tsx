import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useI18n } from "../i18n";

interface ExitGuardDialogProps {
  open: boolean;
  description: string;
  onDismiss(): void;
  onLeave(): void;
}

export function ExitGuardDialog({ open, description, onDismiss, onLeave }: ExitGuardDialogProps) {
  const { t } = useI18n();
  return (
    <Dialog open={open} onOpenChange={(open) => { if (!open) onDismiss(); }}>
      <DialogContent className="max-w-md">
        <DialogHeader>
          <DialogTitle>{t("Exit without saving?")}</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onClick={onDismiss}>
            {t("Back to form")}
          </Button>
          <Button onClick={onLeave}>
            {t("Exit without saving")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
