/**
 * HoYoLAB 亚洲服会话与统计数据桥接。只保存游戏数据，凭据由原生层管理。
 * @since Beta v0.14.2
 */
import TSUserAvatar from "@Sqlm/userAvatar.js";
import TSUserGacha from "@Sqlm/userGacha.js";
import TSUserRecord from "@Sqlm/userRecord.js";
import useAppStore from "@store/app.js";
import useUserStore from "@store/user.js";
import { invoke } from "@tauri-apps/api/core";
import { ref, shallowRef } from "vue";

import { AppCalendarData } from "@/data/index.js";

/** 已验证的游戏角色摘要。
 * @since Beta v0.14.2 */
export type AsiaRole = { uid: string; nickname: string; level: number };

export const roles = shallowRef<Array<AsiaRole>>([]);
export const currentUid = ref<string>("");
export const note = shallowRef<TGApp.Game.DailyNote.DnRes | null>(null);
export const record = shallowRef<TGApp.Game.Record.FullData | null>(null);
export const characters = shallowRef<Array<TGApp.Game.Avatar.AvatarDetail>>([]);
let generation = 0;

/** 只接收由 Rust 生成的界面错误消息。
 * @since Beta v0.14.2 */
async function request<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw publicFailure(error);
  }
}

/** 丢弃底层异常中的请求上下文。
 * @since Beta v0.14.2
 */
function publicFailure(error: unknown): Error {
  if (typeof error === "string" && /^[\u4e00-\u9fffA-Za-z0-9 ·，。（）、-]+$/u.test(error)) {
    return new Error(error);
  }
  return new Error("国际服请求失败，请重新登录或检查网络");
}

/** 隔离不同游戏账号的页面数据与未完成请求。
 * @since Beta v0.14.2 */
function reset(uid: string): void {
  generation++;
  checkinResult.value = "";
  currentUid.value = uid;
  note.value = null;
  record.value = null;
  characters.value = [];
}

/** 统计页面只需游戏角色，不创建米游社账户。
 * @since Beta v0.14.2 */
export async function selectRole(uid: string): Promise<void> {
  const role = roles.value.find((item) => item.uid === uid);
  if (!role) throw new Error("请选择已验证的亚洲服角色");
  const user = useUserStore();
  const app = useAppStore();
  if (uid !== currentUid.value) reset(uid);
  localStorage.removeItem("asia.signedOut");
  app.isLogin = false;
  app.server = "os_asia";
  user.uid = undefined;
  user.cookie = undefined;
  user.briefInfo = { nickname: "", avatar: "", uid: "", desc: "" };
  user.account = {
    uid: "",
    gameBiz: "hk4e_global",
    gameUid: uid,
    isChosen: 1,
    isOfficial: 0,
    level: String(role.level),
    nickname: role.nickname,
    region: "os_asia",
    regionName: "亚洲",
    updated: new Date().toISOString(),
  };
}

/** 恢复当前进程的会话，未登录时保留离线统计选择。
 * @since Beta v0.14.2 */
export async function restore(): Promise<void> {
  const user = useUserStore();
  if (user.account.gameBiz === "hk4e_cn" || localStorage.getItem("asia.signedOut") === "1") return;
  const preferred = user.account.region === "os_asia" ? user.account.gameUid : undefined;
  const seq = generation;
  const next = await request<Array<AsiaRole>>("hoyo_status", { preferred: preferred || null });
  if (seq !== generation || useAppStore().isLogin) return;
  roles.value = next;
  if (!next.length) {
    reset("");
    return;
  }
  const target = next.find((item) => item.uid === preferred) ?? next[0];
  if (target.uid !== currentUid.value || user.account.gameUid !== target.uid)
    await selectRole(target.uid);
}

/** 创建无痕登录窗口。
 * @since Beta v0.14.2 */
export async function openLogin(): Promise<void> {
  await request<void>("hoyo_open");
}

/** 读取用户确认的登录窗口，或者使用手动输入。
 * @since Beta v0.14.2 */
export async function login(cookie?: string, remember = true): Promise<void> {
  startupChecked = true;
  const next = await request<Array<AsiaRole>>("hoyo_login", { cookie: cookie ?? null, remember });
  if (!next.length) throw new Error("未找到绑定的亚服账号");
  reset("");
  roles.value = next;
  await selectRole(next[0].uid);
}

/** 清除会话，已同步的本机统计可离线查阅。
 * @since Beta v0.14.2 */
export async function logout(): Promise<void> {
  await request<void>("hoyo_logout");
  clearAsia();
}

/** 切换后清空界面临时数据，不触碰本地统计。 @since Beta v0.14.2 */
export function clearAsia(): void {
  reset("");
  roles.value = [];
  if (useUserStore().account.region === "os_asia") {
    useUserStore().clearLoginState();
    localStorage.setItem("asia.signedOut", "1");
  }
}

export type AsiaProfile = { id: string; roles: Array<AsiaRole> };

export function listAsia(): Promise<Array<AsiaProfile>> {
  return request("hoyo_profiles");
}

export async function switchAsia(id: string, uid?: string): Promise<void> {
  startupChecked = true;
  const next = await request<Array<AsiaRole>>("hoyo_switch", { id, uid: uid ?? null });
  const target = uid ? next.find((r) => r.uid === uid) : next[0];
  if (!target) throw new Error("未找到亚服角色");
  reset("");
  roles.value = next;
  await selectRole(target.uid);
}

export async function removeAsia(id: string): Promise<boolean> {
  const removed = await request<boolean>("hoyo_remove", { id });
  const active = removed && useUserStore().account.region === "os_asia";
  if (active) clearAsia();
  return active;
}

export async function cancelLogin(): Promise<void> {
  await request<void>("hoyo_cancel");
}

/** 校验异步响应归属。
 * @since Beta v0.14.2 */
function checkSession(seq: number, uid: string): void {
  if (!uid || seq !== generation || uid !== currentUid.value)
    throw new Error("会话已变更，请重新同步");
}

/** 写入原版的战绩表。
 * @since Beta v0.14.2 */
export async function syncRecord(): Promise<void> {
  const seq = generation;
  const uid = currentUid.value;
  const data = await request<TGApp.Game.Record.FullData>("asia_data", { uid, kind: "index" });
  checkSession(seq, uid);
  await TSUserRecord.saveRawRecord(Number(uid), data);
  checkSession(seq, uid);
  record.value = data;
}

/** 更新装备与角色统计。
 * @since Beta v0.14.2 */
export async function syncCharacters(): Promise<void> {
  const seq = generation;
  const uid = currentUid.value;
  const data = await request<Array<TGApp.Game.Avatar.AvatarDetail>>("asia_data", {
    uid,
    kind: "characters",
  });
  checkSession(seq, uid);
  await TSUserAvatar.saveAvatars(uid, data, null);
  checkSession(seq, uid);
  characters.value = data;
}

/** 实时便笺仅在内存中保留。
 * @since Beta v0.14.2 */
export async function syncNote(): Promise<void> {
  const seq = generation;
  const uid = currentUid.value;
  const data = await request<TGApp.Game.DailyNote.DnRes>("asia_data", { uid, kind: "dailyNote" });
  checkSession(seq, uid);
  note.value = data;
}

/** 按角色合并原始祈愿记录并补齐物品编号。
 * @since Beta v0.14.2 */
export async function syncWishes(link?: string, full = false): Promise<number> {
  const seq = generation;
  const uid = currentUid.value;
  const latest: Record<string, string> = {};
  if (!full) {
    await Promise.all(
      ["100", "200", "301", "400", "302", "500"].map(async (pool) => {
        const previous = await TSUserGacha.getGachaCheck(uid, pool);
        if (previous) latest[pool] = previous;
      }),
    );
    checkSession(seq, uid);
  }
  const data = await request<Array<TGApp.Plugins.UIGF.GachaItem>>("asia_wishes", {
    uid,
    link: link ?? null,
    latest,
  });
  checkSession(seq, uid);
  for (const row of data) {
    if (!row.item_id)
      row.item_id = AppCalendarData.find((entry) => entry.name === row.name)?.id.toString() ?? "";
  }
  await TSUserGacha.mergeUIGF(uid, data);
  checkSession(seq, uid);
  return data.length;
}

/** 链接仅在本机后端与剪贴板之间传递。 @since Beta v0.14.2 */
export async function copyWishLink(uid: string, confirm = false): Promise<void> {
  if (!currentUid.value) await restore();
  if (!uid || uid !== currentUid.value || useUserStore().account.gameUid !== uid)
    throw new Error("请在亚服首页登录并选中对应角色");
  await request<void>("asia_copy_wish_link", { uid, confirm });
}

/** 祈愿授权与 HoYoLAB 角色登录分别处理。 @since Beta v0.14.2 */
export async function wishWindow(open: boolean): Promise<void> {
  await request<void>(open ? "wish_open" : "wish_close");
}

/** 统计页面直接刷新时只允许当前会话中的同一角色。
 * @since Beta v0.14.2 */
export async function refreshAsia(
  uid: string,
  kind: "characters" | "index" | "wishes",
  full = false,
): Promise<void> {
  const selected = useUserStore().account;
  if (selected.region !== "os_asia" || selected.gameUid !== uid)
    throw new Error("请在亚服首页登录并选中对应角色");
  await restore();
  if (currentUid.value !== uid) throw new Error("请先在亚服首页登录对应的 HoYoLAB 账号");
  if (kind === "characters") await syncCharacters();
  else if (kind === "wishes") await syncWishes(undefined, full);
  else await syncRecord();
}

/**
 * 获取亚服高难战绩，始终校验当前账号和游戏 UID。
 * @since Beta v0.14.2
 */
export async function requestChallenge<T>(uid: string, kind: string): Promise<T> {
  if (!currentUid.value) await restore();
  if (!uid || currentUid.value !== uid || uid !== useUserStore().account.gameUid)
    throw new Error("请先在亚服首页登录并选择对应的角色");
  const seq = generation;
  const data = await request<T>("asia_data", { uid, kind });
  checkSession(seq, uid);
  return data;
}

export const autoCheckin = ref<boolean>(false);
export function loadPreference(): void {
  autoCheckin.value = localStorage.getItem(checkinKey()) === "1";
}
export function toggleCheckin(): void {
  if (autoCheckin.value) localStorage.setItem(checkinKey(), "1");
  else localStorage.removeItem(checkinKey());
}
let startupChecked = false;
export const checkinResult = ref<string>("");

/** 按当前角色保存自动签到偏好。
 * @since Beta v0.14.2
 */
export function checkinKey(): string {
  return "asia.autoCheckin." + currentUid.value;
}

/** 仅在启动恢复登录时尝试自动签到，页面切换不重复执行。
 * @since Beta v0.14.2
 */
export async function checkin(startup = false): Promise<void> {
  if (startup) {
    if (startupChecked) return;
    startupChecked = true;
    if (!currentUid.value || localStorage.getItem(checkinKey()) !== "1") return;
  }
  const uid = currentUid.value;
  if (!uid) return;
  const seq = generation;
  checkinResult.value = "正在检查今日签到…";
  try {
    const result = await request<string>("asia_checkin", { uid });
    if (seq === generation) checkinResult.value = result;
  } catch (error) {
    if (seq === generation)
      checkinResult.value = error instanceof Error ? error.message : "签到失败，请稍后重试";
  }
}

/** 仅为当前亚服角色提交一次兑换，避免重试引起歧义。 @since Beta v0.14.2 */
export async function redeemAsia(
  uid: string,
  code: string,
  confirm = false,
): Promise<"success" | "claimed" | "authorize"> {
  const account = useUserStore().account;
  if (!uid || uid !== currentUid.value || account.region !== "os_asia" || account.gameUid !== uid)
    throw new Error("当前角色已改变，未提交兑换");
  return await request("asia_redeem", { uid, code, confirm });
}
