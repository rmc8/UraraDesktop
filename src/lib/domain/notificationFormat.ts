import {
  KNOWN_NOTIFICATION_REASONS,
  type GroupedNotification,
} from "$lib/domain/notificationGroups";
import { t } from "$lib/state/i18n.svelte";

/** Build the sentence shown for a (possibly grouped) notification row. */
export function notificationText(group: GroupedNotification): string {
  const reason = KNOWN_NOTIFICATION_REASONS.has(group.reason)
    ? group.reason
    : "other";
  const name = group.actors[0]?.name ?? "";
  if (group.actors.length > 1) {
    return t(`notifications.grouped.${reason}`, {
      name,
      count: group.actors.length - 1,
    });
  }
  return t(`notifications.reason.${reason}`, { name });
}
