import { useState } from "react";
import { probeUrl } from "../lib/tauri";
import type { AuthCredentials, ProbeInfo } from "../types/download";

interface UseAddUrlResult {
  url: string;
  setUrl: (value: string) => void;
  useAuth: boolean;
  setUseAuth: (value: boolean) => void;
  username: string;
  setUsername: (value: string) => void;
  password: string;
  setPassword: (value: string) => void;
  isProbing: boolean;
  error: string | null;
  submit: () => Promise<{ probe: ProbeInfo; auth: AuthCredentials | null } | null>;
}

export function useAddUrl(initialUrl = "https://"): UseAddUrlResult {
  const [url, setUrl] = useState(initialUrl);
  const [useAuth, setUseAuth] = useState(false);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [isProbing, setIsProbing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function submit(): Promise<{
    probe: ProbeInfo;
    auth: AuthCredentials | null;
  } | null> {
    const trimmed = url.trim();
    if (!trimmed || trimmed === "https://" || trimmed === "http://") {
      setError("Please enter a valid http:// or https:// URL.");
      return null;
    }

    const auth: AuthCredentials | null =
      useAuth && username.trim().length > 0
        ? { username: username.trim(), password }
        : null;

    setIsProbing(true);
    setError(null);
    try {
      const probe = await probeUrl(trimmed, auth);
      return { probe, auth };
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
      return null;
    } finally {
      setIsProbing(false);
    }
  }

  return {
    url,
    setUrl,
    useAuth,
    setUseAuth,
    username,
    setUsername,
    password,
    setPassword,
    isProbing,
    error,
    submit,
  };
}
