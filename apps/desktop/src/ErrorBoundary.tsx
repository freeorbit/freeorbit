import { Component, type ErrorInfo, type ReactNode } from "react";

/** Shows a render error in the window instead of unmounting to a blank page. */
export class ErrorBoundary extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error(error, info.componentStack);
  }

  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    // Inline on purpose: this has to show even when a stylesheet is what failed.
    return (
      <pre
        role="alert"
        style={{
          margin: "var(--space-6)",
          whiteSpace: "pre-wrap",
          color: "var(--color-danger)",
          fontFamily: "monospace",
          fontSize: "var(--font-size-small)",
        }}
      >
        {`Something went wrong.\n\n${error.stack ?? error.message}`}
      </pre>
    );
  }
}
