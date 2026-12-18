const STORAGE_KEY = "urara-desktop.onboardingDone";

export const onboardingUi = $state<{
  open: boolean;
  done: boolean;
  initialized: boolean;
  step: number;
}>({
  open: false,
  done: false,
  initialized: false,
  step: 0,
});

export function initOnboarding(): void {
  if (onboardingUi.initialized) return;
  let done = false;
  try {
    done = localStorage.getItem(STORAGE_KEY) === "1";
  } catch {
    done = true;
  }
  onboardingUi.done = done;
  onboardingUi.initialized = true;
  if (!done) {
    onboardingUi.step = 0;
    onboardingUi.open = true;
  }
}

export function completeOnboarding(): void {
  onboardingUi.done = true;
  onboardingUi.open = false;
  try {
    localStorage.setItem(STORAGE_KEY, "1");
  } catch {
    // storage may be unavailable in private contexts
  }
}

export function reopenOnboarding(): void {
  onboardingUi.step = 0;
  onboardingUi.open = true;
}
