import { type TranslationKey, useI18n } from "../../i18n/I18nContext";
import type { InstallationStatus } from "../../ipc/types";
import styles from "./StatusBadge.module.css";

interface StatusBadgeProps {
  status: InstallationStatus;
}

export function StatusBadge({ status }: StatusBadgeProps) {
  const { t } = useI18n();
  const labelKey = `status.${status}` as TranslationKey;

  return (
    <span className={`${styles.badge} ${styles[status]}`} data-go-slot="status-badge">
      {t(labelKey)}
    </span>
  );
}
