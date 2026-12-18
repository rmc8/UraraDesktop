const STORAGE_KEY = "urara-desktop.sidebar";

export const sidebar = $state<{ collapsed: boolean }>({ collapsed: false });

export function initSidebar(): void {
  try {
    sidebar.collapsed = localStorage.getItem(STORAGE_KEY) === "collapsed";
  } catch {
    sidebar.collapsed = false;
  }
}

export function toggleSidebar(): void {
  sidebar.collapsed = !sidebar.collapsed;
  try {
    localStorage.setItem(STORAGE_KEY, sidebar.collapsed ? "collapsed" : "expanded");
  } catch {
    // storage may be unavailable in private contexts
  }
}
