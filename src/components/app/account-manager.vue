<!-- 亚服与国服的本机账号菜单 -->
<template>
  <v-menu
    v-model="opened"
    location="end"
    :close-on-content-click="false"
    :disabled="disabled"
    @update:model-value="onOpen"
  >
    <template #activator="{ props }">
      <v-list-item v-bind="props" title="账号管理" prepend-icon="mdi-account-switch" />
    </template>
    <v-list width="338" max-height="530" density="compact" rounded="lg" aria-label="账号管理">
      <v-list-subheader>国际服 · Asia</v-list-subheader>
      <v-progress-linear v-if="busy" indeterminate />
      <v-list-item v-if="asiaError" :subtitle="asiaError" />
      <v-list-item
        v-for="row in asiaRows"
        :key="row.id + row.uid"
        :active="row.uid !== '' && row.uid === currentUid"
        :title="row.nickname || '原有亚服账号'"
        :subtitle="row.uid ? maskUidTail(row.uid) : '点击验证绑定角色'"
        :disabled="busy"
        @click="run(() => chooseAsia(row.id, row.uid))"
      >
        <template #prepend
          ><v-icon :icon="row.uid && row.uid === currentUid ? 'mdi-check-circle' : 'mdi-earth'"
        /></template>
        <template #append
          ><v-btn
            icon="mdi-minus-circle-outline"
            variant="text"
            size="small"
            title="移除此 HoYoLAB 账号"
            @click.stop="run(() => dropAsia(row.id, row.nickname))"
        /></template>
      </v-list-item>
      <v-list-item title="添加亚服账号" prepend-icon="mdi-plus" :disabled="busy" @click="addAsia" />
      <v-divider />
      <v-list-subheader>国服 · 米游社</v-list-subheader>
      <v-list-item v-if="cnError" :subtitle="cnError" />
      <v-list-item
        v-for="ac in mainland"
        :key="ac.uid + '-' + ac.gameUid"
        :active="selected(ac)"
        :title="ac.nickname || '国服角色'"
        :subtitle="ac.regionName + ' · ' + maskUidTail(ac.gameUid)"
        :disabled="busy"
        @click="run(() => chooseCn(ac))"
      >
        <template #prepend
          ><v-icon :icon="selected(ac) ? 'mdi-check-circle' : 'mdi-account-outline'"
        /></template>
        <template #append
          ><v-btn
            icon="mdi-minus-circle-outline"
            variant="text"
            size="small"
            title="移除此米游社账号"
            @click.stop="run(() => dropCn(ac))"
        /></template>
      </v-list-item>
      <v-list-item title="添加国服账号" prepend-icon="mdi-plus" :disabled="busy" @click="addCn" />
      <template v-if="user.account.gameUid && (currentUid || app.isLogin)">
        <v-divider />
        <v-list-item
          title="当前角色启动时自动签到"
          :subtitle="maskUidTail(user.account.gameUid)"
          :disabled="busy"
          @click="toggle"
        >
          <template #append
            ><v-icon
              :icon="enabled ? 'mdi-toggle-switch' : 'mdi-toggle-switch-off-outline'"
              :color="enabled ? 'primary' : undefined"
              size="30"
          /></template>
        </v-list-item>
      </template>
    </v-list>
  </v-menu>
</template>
<script lang="ts" setup>
import showDialog from "@comp/func/dialog.js";
import showSnackbar from "@comp/func/snackbar.js";
import {
  clearAsia,
  currentUid,
  listAsia,
  removeAsia,
  switchAsia,
  autoCheckin,
  loadPreference,
  toggleCheckin,
} from "@req/asia.js";
import TSUserAccount from "@Sqlm/userAccount.js";
import useAppStore from "@store/app.js";
import useUserStore from "@store/user.js";
import { maskUidTail } from "@utils/display/TGUid.js";
import { computed, ref, shallowRef, watch } from "vue";
import { useRouter } from "vue-router";

defineProps<{ disabled: boolean }>();
const emit = defineEmits<{ "add-cn": [] }>();
type Game = TGApp.Sqlite.Account.Game;
type AsiaRow = { id: string; uid: string; nickname: string };
const user = useUserStore();
const app = useAppStore();
const router = useRouter();
const opened = ref(false);
const busy = ref(false);
const asiaRows = shallowRef<Array<AsiaRow>>([]);
const mainland = shallowRef<Array<Game>>([]);
const asiaError = ref("");
const cnError = ref("");
const cnEnabled = ref(false);
const enabled = computed(() => (currentUid.value ? autoCheckin.value : cnEnabled.value));

watch(
  () => user.account,
  (ac) => {
    if (ac.gameBiz !== "hk4e_cn") return;
    clearAsia();
    app.server = ac.region === "cn_qd01" ? "cn_qd01" : "cn_gf01";
    if (!busy.value && router.currentRoute.value.path === "/") void router.replace("/home");
  },
  { flush: "sync" },
);

function selected(ac: Game): boolean {
  return user.uid === ac.uid && user.account.gameUid === ac.gameUid;
}
function toggle(): void {
  if (currentUid.value) {
    autoCheckin.value = !autoCheckin.value;
    toggleCheckin();
    return;
  }
  if (!app.isLogin || user.account.gameBiz !== "hk4e_cn") return;
  cnEnabled.value = !cnEnabled.value;
  const key = "cn.autoCheckin." + user.account.gameUid;
  if (cnEnabled.value) localStorage.setItem(key, "1");
  else localStorage.removeItem(key);
}
async function run(action: () => Promise<void>): Promise<void> {
  if (busy.value) return;
  busy.value = true;
  try {
    await action();
  } catch (e) {
    showSnackbar.error(
      e instanceof Error && /^[\u4e00-\u9fffA-Za-z0-9 ·，。（）、-]+$/u.test(e.message)
        ? e.message
        : "账号操作失败，请检查登录状态",
    );
  } finally {
    busy.value = false;
  }
}
async function load(): Promise<void> {
  asiaError.value = "";
  cnError.value = "";
  mainland.value = [];
  asiaRows.value = [];
  loadPreference();
  cnEnabled.value = localStorage.getItem("cn.autoCheckin." + user.account.gameUid) === "1";
  await Promise.all([
    listAsia()
      .then((list) => {
        asiaRows.value = list.flatMap((p) =>
          p.roles.length
            ? p.roles.map((r) => ({ id: p.id, uid: r.uid, nickname: r.nickname }))
            : [{ id: p.id, uid: "", nickname: "" }],
        );
      })
      .catch(() => {
        asiaError.value = "无法读取亚服目录，请检查钥匙串访问权限";
      }),
    TSUserAccount.account
      .getAllUid()
      .then(async (ids) => {
        const games = await Promise.all(
          ids.map(async (id) => await TSUserAccount.game.getAccount(id)),
        );
        mainland.value = games.flat().filter((ac) => ac.gameBiz === "hk4e_cn");
      })
      .catch(() => {
        cnError.value = "无法读取国服账号，请稍后重试";
      }),
  ]);
}
function onOpen(value: boolean): void {
  if (value) void run(load);
}
function addAsia(): void {
  opened.value = false;
  void router.push("/?add=asia");
}
function addCn(): void {
  opened.value = false;
  emit("add-cn");
}
async function go(path: string): Promise<void> {
  opened.value = false;
  if (router.currentRoute.value.path === path) user.accountRevision++;
  await router.replace(path);
}
async function chooseAsia(id: string, uid: string): Promise<void> {
  await switchAsia(id, uid || undefined);
  await go("/");
}
async function chooseCn(ac: Game): Promise<void> {
  if (!selected(ac)) {
    const target = await TSUserAccount.account.getAccount(ac.uid);
    if (!target) {
      showSnackbar.warn("请重新添加该国服账号");
      return;
    }
    if (!(await user.switchGameAccount(ac.gameUid, target))) return;
    app.isLogin = true;
  }
  await go("/home");
}
async function dropAsia(id: string, name: string): Promise<void> {
  if (
    !(await showDialog.check(
      "移除 HoYoLAB 账号",
      "将移除" + (name || "该角色") + "所属账号的全部登录信息。保留本地战绩、祈愿与养成记录。",
    ))
  )
    return;
  const active = await removeAsia(id);
  if (active) await go("/");
  else await load();
}
async function dropCn(ac: Game): Promise<void> {
  if (
    !(await showDialog.check(
      "移除米游社账号",
      "移除 " + maskUidTail(ac.gameUid) + " 所属账号及其绑定角色的登录信息，保留本机游戏记录。",
    ))
  )
    return;
  if (user.uid === ac.uid) {
    app.isLogin = await user.removeAccount(ac.uid);
    if (!app.isLogin) localStorage.setItem("asia.signedOut", "1");
    await go("/home");
  } else {
    await TSUserAccount.account.deleteAccount(ac.uid);
    await load();
  }
}
</script>
