import { useEffect, useState } from "react";

import { commands, errorText, unwrap, useAction, type ToolServer } from "@freeorbit/plugin-client";
import { Button, counted, FormRow, ErrorLine, Status, TextField } from "@freeorbit/ui-kit";

import styles from "./Settings.module.css";

// app-settings-tool and app-settings-tool-empty (APP-32). The user runs the
// servers and gives only their addresses. What each plugin may use of them is
// on its page in the Catalog (APP-33).
export function ToolServerRows() {
  const [servers, setServers] = useState<ToolServer[] | null>(null);
  const [address, setAddress] = useState("");
  const { busy, error, setError, run } = useAction();

  const load = () => unwrap(commands.toolServers()).then(setServers);

  useEffect(() => {
    load().catch((err: unknown) => setError(errorText(err)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  if (!servers) {
    return (
      <FormRow label="Tool servers" note={error ? undefined : "Checking your tool servers…"}>
        <ErrorLine text={error} />
      </FormRow>
    );
  }

  const connect = () =>
    void run(async () => {
      setServers(await unwrap(commands.connectToolServer(address)));
      setAddress("");
    });
  const check = () => void run(load);
  const remove = (gone: string) =>
    void run(async () => {
      await unwrap(commands.removeToolServer(gone));
      await load();
    });

  const note =
    servers.length === 0
      ? "Nothing is connected. Add the address of a server you run, so the assistant can reach the web. The app does not install or start it."
      : "You run these servers. The app does not install or start them. What each plugin may use is on its page in the Catalog.";

  return (
    <>
      <FormRow label="Tool servers" note={note}>
        <div className={styles.servers}>
          {servers.map((server) => (
            <div key={server.address}>
              <div className={styles.buttons}>
                <span className={styles.address}>{server.address}</span>
                <Button size="small" disabled={busy} onClick={check}>
                  Check again
                </Button>
                <Button size="small" disabled={busy} onClick={() => remove(server.address)}>
                  Remove
                </Button>
              </div>
              <div className={styles.serverNote}>
                {server.answering ? (
                  <Status state="done">Connected. {counted(server.found, "tool", "tools")} found.</Status>
                ) : (
                  <Status state="waiting">Not answering.</Status>
                )}
                {!server.encrypted && " This is another computer. What a plugin sends goes there, and it is not encrypted."}
              </div>
            </div>
          ))}
          <div className={styles.buttons}>
            <TextField
              className={styles.address}
              aria-label="Tool server address"
              placeholder="http://127.0.0.1:8931/mcp"
              value={address}
              onChange={(event) => setAddress(event.target.value)}
            />
            <Button size="small" disabled={busy || !address.trim()} onClick={connect}>
              Connect
            </Button>
          </div>
        </div>
      </FormRow>
      <ErrorLine text={error} />
    </>
  );
}
