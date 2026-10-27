import type { ComponentType } from "react";

export function placeholder(label: string): ComponentType {
  function Placeholder() {
    return <p>degoogle-gmail: {label}</p>;
  }
  Placeholder.displayName = `Placeholder(${label})`;
  return Placeholder;
}
