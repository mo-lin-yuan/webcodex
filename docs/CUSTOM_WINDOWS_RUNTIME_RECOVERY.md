# Custom Windows deployment: launcher and cold-start recovery

Scope: the personal integration distribution, not an upstream default or a change to the Rust runtime.

## Launch and close

The included `scripts/windows/Launch-Or-Show-WebCodex.vbs` is the tested local launcher. A Windows shortcut invokes it via wscript.exe with //B //Nologo. It uses Schedule.Service COM to run the existing, authorized WebCodex Elevated Manual task, which starts the GUI executable and uses the native single-instance callback when Desktop is already running. The optional existing WebCodex Window Wake task can use the same script. Do not broaden task ACLs or create a new privileged launch route as part of this setup. Use the existing authorized task and installation paths. Clicking X hides the UI; the background service remains active. The existing elevated login task has a 30-second delay (PT30S). The launch script contains no credentials and is not an installer.

## Managed worktree root

The runner's policy.managed_worktree_root, when explicitly configured, must be an existing absolute non-redirected directory inside the effective allowed roots. It is a global workspace setting, not a disposable installation artifact. Never remove or relocate that directory merely because it is empty. Keep managed worktrees outside versioned installation directories. Choose an existing, permitted location on the deployment machine (for example, a dedicated git-worktrees directory); project-specific Git worktrees can be relocated separately with git worktree move and their project registration paths updated.

Before cleanup, inspect the actual startup-bound runner.toml and the Desktop, scheduled-task, shortcut and project-registry references. Do not upload the real TOML, tokens, private logs, databases, machine identity, or session history. Do not overwrite a live database with an older backup.

Migration procedure:

1. Confirm active jobs and the target directory, preserve a private rollback copy and ACL, then change only the root field in a candidate config. Run webcodex-runner --config PATH --check-config.
2. Atomically install the validated candidate. Repeat the native check. Use check_runner_config and generation-fenced reload_runner_config for hot activation where supported.
3. Remove the old empty root only after references and active policy are verified, then rerun the native configuration check with the old path absent.
4. With no active jobs, stop all owned Desktop/Server/Runner processes and confirm the local listener is gone. Start through the existing launch task. Verify new process identities, healthy Server, connected Runner and tunnel, unchanged project inventory, persisted config and no lost jobs. Keep a local recovery path in case remote access drops.
5. Verify actual remote MCP access. A healthy previously running process or a compatible executable version is not sufficient cold-start evidence. Actual Windows sign-in trigger timing requires an additional login/reboot test.

## Verified incident and limits (2026-12-11)

After a worktree relocation, the configured old root was removed while an existing Runner was still running. On the next cold start, the Runner exited with code 2 because policy.managed_worktree_root did not exist; Desktop then stopped Server. Restoring the directory recovered access. The final fix relocated the global configured root, validated and hot-reloaded it, removed the temporary old root, and passed a full stop/start through the existing login task with new Desktop, Server and Runner processes, the old root absent, all 175 projects online and zero lost jobs. Remote MCP access was re-established. The observed deployed runtime commit was b7a68729b133ee9815f114b2466fcd2ab21e0b71. The source integration branch subsequently contains additional upstream changes; these deployment records are not evidence those changes are deployed or tested.

The revised VBS launcher passed five real shortcut-open and native-close cycles with the same Desktop PID and no new visible console detected during sampling, a limited-user launch/close test, and the compatibility wake entry test. A further launch/close passed after removal of the legacy PowerShell launcher. No original terminal popup was reliably reproduced. The complete Windows reboot/sign-in timing was not retested after the root migration. The actual deployment repair was configuration-only; no Rust binary was changed.
