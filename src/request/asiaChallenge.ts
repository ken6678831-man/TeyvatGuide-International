/**
 * 亚洲服高难挑战分项同步。
 * @since Beta v0.14.2
 */

import showLoading from "@comp/func/loading.js";
import showSnackbar from "@comp/func/snackbar.js";
import { requestChallenge } from "@req/asia.js";
import TSUserAbyss from "@Sqlm/userAbyss.js";
import TSUserChallenge from "@Sqlm/userChallenge.js";
import TSUserCombat from "@Sqlm/userCombat.js";

/**
 * 独立刷新项。
 * @since Beta v0.14.2
 */
type Activity = "abyss" | "combat" | "challenge";

/**
 * 各期分别写入，上期不可查时保留本期。
 * @since Beta v0.14.2
 */
async function abyss(uid: string, period: 1 | 2): Promise<string> {
  const data = await requestChallenge<TGApp.Game.Abyss.FullData>(
    uid,
    period === 1 ? "abyss1" : "abyss2",
  );
  if (!data.is_unlock) return "未解锁";
  if (!Number(data.schedule_id) || !Array.isArray(data.floors))
    throw new Error("深渊档期数据不完整");
  for (const floor of data.floors) {
    for (const level of floor.levels) {
      level.top_half_floor_monster ??= [];
      level.bottom_half_floor_monster ??= [];
    }
  }
  await TSUserAbyss.saveAbyss(uid, data);
  return data.total_star + " 星";
}

/**
 * 同步剧诗各期详情。
 * @since Beta v0.14.2
 */
async function combat(uid: string): Promise<string> {
  const response = await requestChallenge<TGApp.Game.Combat.CombatRes>(uid, "combat");
  if (!response.is_unlock) return "未解锁";
  if (!response.data?.length) return "暂无档期";
  const entries = response.data.filter((item) => Number(item.schedule.schedule_id) > 0);
  for (const entry of entries) await TSUserCombat.saveCombat(uid, entry);
  return entries.length + " 期";
}

/**
 * 同步幽境危战各期单人及联机成绩。
 * @since Beta v0.14.2
 */
async function challenge(uid: string): Promise<string> {
  const response = await requestChallenge<TGApp.Game.Challenge.ChallengeRes>(uid, "challenge");
  if (!response.is_unlock) return "未解锁";
  if (!response.data?.length) return "暂无档期";
  const entries = response.data.filter((item) => Number(item.schedule.schedule_id) > 0);
  for (const entry of entries) {
    entry.blings ??= [];
    for (const record of [entry.single, entry.mp]) {
      record.best ??= null;
      record.challenge ??= [];
      for (const fight of record.challenge) {
        fight.best_avatar ??= [];
        fight.monster.tags ??= [];
        fight.monster.desc ??= [];
      }
    }
    await TSUserChallenge.saveChallenge(uid, entry);
  }
  const saved = await TSUserChallenge.getChallenge(uid);
  if (entries.some((item) => !saved.some((row) => row.id === Number(item.schedule.schedule_id))))
    throw new Error("危战返回数据与当前版本不兼容");
  return entries.length + " 期";
}

/**
 * 每个接口独立处理，报告失败的具体档期。
 * @since Beta v0.14.2
 */
export async function syncChallenges(uid: string, activity?: Activity): Promise<string> {
  const items = <const>[
    ["abyss", "深渊本期", () => abyss(uid, 1)],
    ["abyss", "深渊上期", () => abyss(uid, 2)],
    ["combat", "剧诗", () => combat(uid)],
    ["challenge", "幽境危战", () => challenge(uid)],
  ];
  const lines: Array<string> = [];
  for (const [kind, label, run] of items) {
    if (activity && kind !== activity) continue;
    try {
      lines.push(label + " " + (await run()));
    } catch (error) {
      const reason =
        error instanceof Error && /[\u4e00-\u9fff]/u.test(error.message)
          ? error.message
          : "数据不可用";
      lines.push(label + "失败（" + reason + "）");
    }
  }
  return lines.join(" · ");
}

/**
 * 从高难挑战页面刷新当前 UID 的档期列表。
 * @since Beta v0.14.2
 */
export async function refreshActivity(
  uid: string | undefined,
  kind: Activity,
  load: () => Promise<void>,
): Promise<void> {
  if (!uid) {
    showSnackbar.warn("请在亚服首页选择角色");
    return;
  }
  await showLoading.start("正在同步亚洲服挑战数据");
  try {
    const result = await syncChallenges(uid, kind);
    await load();
    if (result.includes("失败")) showSnackbar.warn(result, 6000);
    else showSnackbar.success(result, 3500);
  } catch {
    showSnackbar.error("加载亚服挑战记录失败");
  } finally {
    await showLoading.end();
  }
}
