import type { ButtonHTMLAttributes } from "react";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "default" | "primary";
}

export function Button({
  variant = "default",
  className = "",
  children,
  type = "button",
  ...rest
}: ButtonProps) {
  const variantClass = variant === "primary" ? "idm-btn--primary" : "";
  return (
    <button
      type={type}
      className={`idm-btn ${variantClass} ${className}`.trim()}
      {...rest}
    >
      {children}
    </button>
  );
}
