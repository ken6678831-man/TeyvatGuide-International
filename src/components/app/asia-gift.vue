<!-- 原神亚服兑换码与本机记录 -->
<template>
  <section class="gift" aria-label="兑换码">
    <form class="gift-line" @submit.prevent="submit">
      <label for="asia-gift-code"><v-icon icon="mdi-gift-outline" size="21" /> 兑换码</label>
      <input
        id="asia-gift-code"
        v-model="input"
        :disabled="pending"
        autocomplete="off"
        autocorrect="off"
        :spellcheck="false"
        placeholder="输入或粘贴一个兑换码"
      />
      <button class="submit-code" type="submit" :disabled="pending || disabled || !input.trim()">
        {{ pending ? "处理中…" : "兑换" }}
      </button>
      <button type="button" :aria-expanded="expanded" @click="expanded = !expanded">
        兑换记录（{{ history.length }}）
      </button>
      <button type="button" class="official" @click="official">
        官方兑换页 <v-icon icon="mdi-open-in-new" size="15" />
      </button>
    </form>
    <p v-if="message" role="status">{{ message }}</p>
    <div v-if="expanded" class="history">
      <div class="gift-line">
        <small
          >仅显示本机为 {{ role.nickname }} ·
          {{ maskUidTail(role.uid) }} 确认的结果，时间为本机查询时间。</small
        >
        <button v-if="history.length" type="button" :disabled="pending" @click="clearHistory">
          清空记录
        </button>
      </div>
      <p v-if="!history.length">暂无兑换记录</p>
      <ul v-else>
        <li v-for="entry in history" :key="entry.code">
          <strong>{{ entry.code }}</strong>
          <span>{{ entry.result === "success" ? "兑换成功" : "已使用或同类奖励已领" }}</span>
          <time>{{ new Date(entry.time).toLocaleString("zh-CN") }}</time>
        </li>
      </ul>
    </div>
  </section>
</template>
<script lang="ts" setup>
import showDialog from "@comp/func/dialog.js";
import { type AsiaRole, currentUid, redeemAsia, wishWindow } from "@req/asia.js";
import { openUrl } from "@tauri-apps/plugin-opener";
import { maskUidTail } from "@utils/display/TGUid.js";
import { isValidRedeemCode } from "@utils/game/redeemCode.js";
import { ref, shallowRef } from "vue";

type GiftProps = { role: AsiaRole; disabled: boolean };
type Entry = { code: string; time: number; result: "success" | "claimed" };
const props = defineProps<GiftProps>();
const uid = props.role.uid;
const storageKey = "asia.gifts.v1." + uid;
const input = ref("");
const pending = ref(false);
const expanded = ref(false);
const message = ref("");
const history = shallowRef<Array<Entry>>(readHistory());

function readHistory(): Array<Entry> {
  try {
    const data: unknown = JSON.parse(localStorage.getItem(storageKey) ?? "[]");
    if (Array.isArray(data))
      return data.filter(
        (item) =>
          typeof item?.code === "string" &&
          isValidRedeemCode(item.code) &&
          Number.isFinite(item.time) &&
          (item.result === "success" || item.result === "claimed"),
      );
  } catch {
    message.value = "无法读取本机兑换记录";
  }
  return [];
}

async function official(): Promise<void> {
  try {
    await openUrl("https://genshin.hoyoverse.com/en/gift");
  } catch {
    message.value = "无法打开官方兑换页，请检查默认浏览器";
  }
}

async function clearHistory(): Promise<void> {
  if (!(await showDialog.check("清空当前角色的兑换记录", "只清除本机记录，不会撤销兑换。"))) return;
  try {
    localStorage.removeItem(storageKey);
    history.value = [];
    message.value = "";
  } catch {
    message.value = "无法清空本机记录";
  }
}

async function submit(): Promise<void> {
  if (pending.value || props.disabled || uid !== currentUid.value) return;
  const code = input.value.trim();
  if (!isValidRedeemCode(code)) {
    message.value = "请一次输入一个有效兑换码";
    return;
  }
  const same = (row: Entry): boolean => row.code.toUpperCase() === code.toUpperCase();
  const previous = history.value.find(same);
  if (previous?.result === "success") {
    message.value = "该角色已成功兑换此码，无需重复提交";
    expanded.value = true;
    return;
  }
  pending.value = true;
  message.value = "";
  const target = props.role.nickname + " · Asia · " + maskUidTail(uid);
  try {
    if (
      !(await showDialog.checkF({
        title: "确认兑换",
        text: target + "\n" + code + (previous ? "\n此前官方已提示使用过或同类奖励已领。" : ""),
        confirmLabel: "确认兑换",
      }))
    )
      return;
    if (currentUid.value !== uid) return;
    let result = await redeemAsia(uid, code);
    if (result === "authorize") {
      if (
        !(await showDialog.checkF({
          title: "需要 HoYoverse 账号授权",
          text: "请在官方窗口登录同一账号。仅在本次运行中使用该授权，不会退出 HoYoLAB。",
          confirmLabel: "打开官方账号页",
        }))
      )
        return;
      if (currentUid.value !== uid) return;
      await wishWindow(true);
      try {
        if (
          !(await showDialog.checkF({
            title: "登录后确认兑换",
            text: "请保持登录窗口打开。\n" + target + "\n" + code,
            confirmLabel: "已登录，兑换",
          }))
        )
          return;
        if (currentUid.value !== uid) return;
        result = await redeemAsia(uid, code, true);
      } finally {
        await wishWindow(false).catch(() => undefined);
      }
    }
    if (result !== "success" && result !== "claimed") {
      message.value = "未能确认兑换，请前往官方兑换页查看";
      return;
    }
    message.value =
      result === "success"
        ? "兑换成功，请到游戏邮件领取奖励"
        : "官方提示此码已使用或同类奖励已领取。";
    input.value = "";
    history.value = [
      { code, result, time: Date.now() },
      ...history.value.filter((row) => !same(row)),
    ];
    try {
      localStorage.setItem(storageKey, JSON.stringify(history.value));
    } catch {
      message.value += " 本机记录保存失败。";
    }
  } catch (error) {
    message.value = error instanceof Error ? error.message : "兑换结果未确认，请查看游戏邮件";
  } finally {
    pending.value = false;
  }
}
</script>
<style lang="scss" scoped>
.gift {
  padding: 14px 20px;
  border: 1px solid var(--common-shadow-1);
  border-radius: 16px;
  margin-bottom: 18px;
  background: var(--box-bg-1);
  color: var(--box-text-1);
}

.gift-line,
li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}

label {
  font-size: 17px;
}

input,
button {
  padding: 8px 13px;
  border: 1px solid var(--common-shadow-2);
  border-radius: 9px;
  color: inherit;
  font: inherit;
}

input {
  min-width: 150px;
  flex: 1;
  background: var(--app-page-bg);
}

button {
  cursor: pointer;
}

button:disabled {
  cursor: default;
  opacity: 0.55;
}

button:enabled:hover {
  box-shadow: inset 0 0 0 1px currentcolor;
}

.submit-code {
  background: var(--tgc-yellow-2);
  color: #192b49ff;
}

.official {
  border: 0;
  color: var(--box-text-4);
}

.history,
p {
  margin-top: 12px;
}

small,
strong {
  flex: 1;
  overflow-wrap: anywhere;
}

ul {
  max-height: 220px;
  padding: 0;
  overflow-y: auto;
}

li {
  padding: 10px 0;
  border-bottom: 1px solid var(--common-shadow-1);
}

time,
small {
  color: var(--box-text-4);
  font-size: 13px;
}
</style>
