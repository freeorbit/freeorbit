import { useEffect, useState } from "react";

import { commands, errorText, unwrap, useAction, type ToolServer } from "@dealphabet/plugin-client";
import { Button, counted, ErrorLine, FormRow, Select, Status } from "@dealphabet/ui-kit";

import styles from "./Settings.module.css";

// app-settings-tool and app-settings-tool-empty (APP-32). The user runs the
// server. The app connects to it and calls one tool, and never sets it up.
export function ToolServerRows() {
  const [server, setServer] = useState<ToolServer | null>(null);
  const [address, setAddress] = useState("");
  const [text, setText] = useState("");
  const { busy, error, setError, run } = useAction();

  const show = (next: ToolServer) => {
    setServer(next);
    setAddress(next.address ?? "");
    setText(next.text);
  };

  const load = () => unwrap(commands.toolServer()).then(show);

  useEffect(() => {
    load().catch((err: unknown) => setError(errorText(err)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (!server) return <ErrorLine text={error} />;

  const connect = () => void run(async () => show(await unwrap(commands.connectToolServer(address))));
  const check = () => void run(load);
  const remove = () =>
    void run(async () => {
      await unwrap(commands.removeToolServer());
      await load();
    });
  const choose = (tool: string, sent: string) =>
    void run(async () => show(await unwrap(commands.setToolChoice(tool, sent))));

  if (!server.address) {
    return (
      <>
        <FormRow
          label="Tool server"
          note="Nothing is connected. Add the address of a server you run, so the assistant can reach the web. The app does not install or start it."
        >
          <input
            className={styles.address}
            aria-label="Tool server address"
            placeholder="http://127.0.0.1:8931/mcp"
            value={address}
            onChange={(event) => setAddress(event.target.value)}
          />
          <Button disabled={busy || !address.trim()} onClick={connect}>
            Connect
          </Button>
        </FormRow>
        <ErrorLine text={error} />
      </>
    );
  }

  const tool = server.tool ?? "";
  return (
    <>
      <FormRow
        label="Tool server"
        note={
          <>
            {server.answering ? (
              <Status state="done">Connected. {counted(server.found, "tool", "tools")} found.</Status>
            ) : (
              <Status state="failed">Not answering.</Status>
            )}{" "}
            You run this server. The app does not install or start it.
          </>
        }
      >
        <span>
          {server.address}
          {!server.encrypted && " (not encrypted)"}
        </span>
        <Button disabled={busy} onClick={check}>
          Check again
        </Button>
        <Button disabled={busy} onClick={remove}>
          Remove
        </Button>
      </FormRow>
      <FormRow label="Tool to use" note="Called once each time you press a button that needs it, such as Find a guide.">
        <Select
          label="Tool to use"
          value={tool}
          options={(server.tools.includes(tool) || !tool ? server.tools : [tool, ...server.tools]).map((name) => ({
            value: name,
            label: name,
          }))}
          onChange={(next) => choose(next, text)}
        />
      </FormRow>
      <FormRow label="Text to send" note="{service} becomes the service name. What comes back is only text for the assistant.">
        <input
          className={styles.address}
          aria-label="Text to send"
          value={text}
          onChange={(event) => setText(event.target.value)}
          onBlur={() => {
            if (text.trim() !== server.text) choose(tool, text);
          }}
        />
      </FormRow>
      <ErrorLine text={error} />
    </>
  );
}
