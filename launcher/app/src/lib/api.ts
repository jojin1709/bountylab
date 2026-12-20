// Typed wrappers around the Rust commands (see src-tauri/src/commands.rs).
import { invoke } from '@tauri-apps/api/core';

export type Difficulty = 'easy' | 'medium' | 'hard';

export interface LabSummary {
  id: string;
  name: string;
  company: string;
  category: string;
  difficulty: Difficulty;
  summary: string;
  bugs: number;
  points: number;
  found: number;
  earned: number;
  hints: number;
  hints_revealed: number;
  solution_unlocked: boolean;
  source: 'official' | 'community';
  author: string | null;
}

export interface BugView {
  id: string;
  title: string;
  severity: string;
  cwe: string;
  points: number;
  found: boolean;
}

export interface AccountView {
  email: string;
  password: string;
  role: string;
}

export interface HintSlot {
  index: number;
  bug: string;
  revealed: boolean;
  text: string | null;
}

export interface LabDetail extends LabSummary {
  scope_in: string[];
  scope_out: string[];
  hosts: string[];
  accounts: AccountView[];
  bugs_detail: BugView[];
  hints_detail: HintSlot[];
  trust_warning: string | null;
}

export interface AppUpdate {
  current: string;
  latest: string;
  url: string;
  published_at: string;
  up_to_date: boolean;
}

export interface EngineStatus {
  docker: string | null;
  compose: string | null;
  error: string | null;
  proxy_running: boolean;
  hosts_block: boolean;
  port_80_free: boolean;
}

export interface RouteView {
  host: string;
  port: number;
  service: string;
  lab_id: string;
}

export interface HostsStatus {
  block_present: boolean;
  routes: RouteView[];
  warnings: string[];
  proxy_running: boolean;
}

export interface HintView {
  index: number;
  total: number;
  bug: string;
  text: string;
}

export interface SubmitResult {
  ok: boolean;
  message: string;
  bug: string | null;
  points: number;
  found: number;
  total: number;
  lab_complete: boolean;
}

export interface UpdateView {
  updated: string[];
  unchanged: string[];
}

export interface SystemStatus {
  wsl_available: boolean;
  wsl_detail: string;
  wslconfig_path: string;
  wslconfig_exists: boolean;
  wslconfig_memory: string | null;
  wslconfig_processors: string | null;
}

export const api = {
  labsDir: () => invoke<string>('labs_dir'),
  listLabs: () => invoke<LabSummary[]>('list_labs'),
  labDetail: (id: string) => invoke<LabDetail>('lab_detail', { id }),
  engineStatus: () => invoke<EngineStatus>('engine_status'),
  labState: (id: string) => invoke<string>('lab_state', { id }),
  startLab: (id: string) => invoke<string>('start_lab', { id }),
  stopLab: (id: string) => invoke<string>('stop_lab', { id }),
  resetLab: (id: string) => invoke<string>('reset_lab', { id }),
  labLogs: (id: string, tail: number) => invoke<string>('lab_logs', { id, tail }),
  revealHint: (id: string) => invoke<HintView | null>('reveal_hint', { id }),
  submitFlag: (id: string, flag: string) =>
    invoke<SubmitResult>('submit_flag', { id, flag }),
  labSolution: (id: string, giveUp: boolean) =>
    invoke<string>('lab_solution', { id, giveUp }),
  reportTemplate: (id: string) => invoke<string>('report_template', { id }),
  hostsStatus: () => invoke<HostsStatus>('hosts_status'),
  hostsAdd: () => invoke<string>('hosts_add'),
  hostsRemove: () => invoke<string>('hosts_remove'),
  updateLabs: () => invoke<UpdateView>('update_labs'),
  systemStatus: () => invoke<SystemStatus>('system_status'),
  writeWslconfig: () => invoke<string>('write_wslconfig'),
  installDocker: () => invoke<string>('install_docker'),
  startDockerEngine: () => invoke<string>('start_docker_engine'),
  checkAppUpdate: () => invoke<AppUpdate>('check_app_update'),
  setExitBehavior: (stopLabs: boolean) =>
    invoke<void>('set_exit_behavior', { stopLabs }),
  stopAllLabs: () => invoke<string>('stop_all_labs'),
  privacyPolicy: () => invoke<string>('privacy_policy'),
  termsOfUse: () => invoke<string>('terms_of_use')
};
