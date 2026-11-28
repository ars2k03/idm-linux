import { useEffect, useRef, type FormEvent } from "react";
import { useAddUrl } from "../../hooks/use-add-url";
import type { AuthCredentials, ProbeInfo } from "../../types/download";
import { Button } from "../ui/button";
import { Checkbox } from "../ui/checkbox";
import { Dialog } from "../ui/dialog";
import { TextField } from "../ui/text-field";

interface AddUrlDialogProps {
  initialUrl?: string;
  onClose: () => void;
  onProbed: (probe: ProbeInfo, auth: AuthCredentials | null) => void;
}

export function AddUrlDialog({
  initialUrl = "https://",
  onClose,
  onProbed,
}: AddUrlDialogProps) {
  const {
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
  } = useAddUrl(initialUrl);

  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const el = inputRef.current;
    if (!el) return;
    el.focus();
    if (url === "https://") {
      el.setSelectionRange(url.length, url.length);
    } else {
      el.select();
    }
  }, []);

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    const result = await submit();
    if (result) {
      onProbed(result.probe, result.auth);
    }
  }

  return (
    <Dialog title="Enter new address to download" width={576} onClose={onClose}>
      <form className="add-url-form" onSubmit={handleSubmit}>
        <div className="add-url-top">
          <label className="add-url-label" htmlFor="idm-add-url-input">
            Address:
          </label>
          <input
            ref={inputRef}
            id="idm-add-url-input"
            type="text"
            className="idm-input add-url-input"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            disabled={isProbing}
            placeholder="https://example.com/file.zip"
          />
          <Button
            type="submit"
            variant="primary"
            className="add-url-action-btn"
            disabled={isProbing}
          >
            {isProbing ? "Checking..." : "OK"}
          </Button>
        </div>

        <div className="add-url-bottom">
          <fieldset className="idm-fieldset add-url-auth">
            <legend className="idm-legend">
              <Checkbox
                label="Use authorization"
                checked={useAuth}
                onChange={(e) => setUseAuth(e.target.checked)}
                disabled={isProbing}
              />
            </legend>
            <div className="add-url-auth-grid">
              <label className={!useAuth ? "idm-muted" : ""} htmlFor="idm-auth-user">
                Login
              </label>
              <TextField
                id="idm-auth-user"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                disabled={!useAuth || isProbing}
              />
              <label className={!useAuth ? "idm-muted" : ""} htmlFor="idm-auth-pass">
                Password
              </label>
              <TextField
                id="idm-auth-pass"
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                disabled={!useAuth || isProbing}
              />
            </div>
          </fieldset>

          <Button
            type="button"
            className="add-url-action-btn"
            onClick={onClose}
            disabled={isProbing}
          >
            Cancel
          </Button>
        </div>

        {error && <div className="idm-inline-error">{error}</div>}
      </form>
    </Dialog>
  );
}
