import type { InputHTMLAttributes } from "react";

interface TextFieldProps extends InputHTMLAttributes<HTMLInputElement> {}

export function TextField({ className = "", ...rest }: TextFieldProps) {
  return <input className={`idm-input ${className}`.trim()} {...rest} />;
}
