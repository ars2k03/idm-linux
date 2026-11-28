import { useState } from "react";
import { openFile, openFolder } from "../lib/tauri";

const SUPPRESS_KEY = "idm-linux:suppress-complete-dialog";

export function shouldSuppressCompleteDialog(): boolean {
  try {
    return localStorage.getItem(SUPPRESS_KEY) === "true";
  } catch {
    return false;
  }
}

export function useComplete(savePath: string) {
  const [dontShowAgain, setDontShowAgain] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function toggleDontShowAgain(checked: boolean) {
    setDontShowAgain(checked);
    try {
      localStorage.setItem(SUPPRESS_KEY, checked ? "true" : "false");
    } catch {
      return;
    }
  }

  async function handleOpenFile(): Promise<boolean> {
    setError(null);
    try {
      await openFile(savePath);
      return true;
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
      return false;
    }
  }

  async function handleOpenFolder(): Promise<boolean> {
    setError(null);
    try {
      await openFolder(savePath);
      return true;
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
      return false;
    }
  }

  return {
    dontShowAgain,
    toggleDontShowAgain,
    error,
    handleOpenFile,
    handleOpenFolder,
  };
}
