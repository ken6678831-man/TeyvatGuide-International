<template>
  <v-btn
    :loading="pending"
    :disabled="disabled || pending"
    prepend-icon="mdi-content-copy"
    variant="tonal"
    @click="copy"
    >复制祈愿链接</v-btn
  >
</template>
<script lang="ts" setup>
import showDialog from "@comp/func/dialog.js";
import showSnackbar from "@comp/func/snackbar.js";
import { copyWishLink, wishWindow } from "@req/asia.js";
import { ref } from "vue";

const props = defineProps<{ uid: string; disabled: boolean }>();
const pending = ref(false);

/** 仅在用户确认后请求新链接。 @since Beta v0.14.2 */
async function copy(): Promise<void> {
  if (pending.value || props.disabled) return;
  pending.value = true;
  const uid = props.uid;
  try {
    const ok = await showDialog.check(
      "复制祈愿链接",
      "持有链接的人可读取你的祈愿记录。剪贴板可能同步到其他设备，请仅粘贴到可信工具，用完后复制其他内容。",
    );
    if (!ok || props.uid !== uid || props.disabled) return;
    try {
      await copyWishLink(uid);
    } catch (reason) {
      if (!(reason instanceof Error) || !reason.message.startsWith("当前会话缺少祈愿授权"))
        throw reason;
      const proceed = await showDialog.checkF({
        title: "需要单独授权祈愿记录",
        text: "HoYoLAB 角色登录仍保留。请在 HoYoverse 官方账号页登录同一账号，允许应用使用本次会话申请祈愿链接。授权仅在本次运行中保留。",
        confirmLabel: "打开官方账号页",
      });
      if (!proceed || props.uid !== uid || props.disabled) return;
      await wishWindow(true);
      try {
        const done = await showDialog.checkF({
          title: "确认祈愿授权",
          text: "请先在新窗口完成 HoYoverse 登录，保持该窗口打开，再回到这里确认。",
          confirmLabel: "已登录，复制链接",
        });
        if (!done || props.uid !== uid || props.disabled) return;
        await copyWishLink(uid, true);
      } finally {
        await wishWindow(false);
      }
    }
    showSnackbar.success("祈愿链接已复制，请尽快粘贴到可信工具");
  } catch (error) {
    showSnackbar.error(error instanceof Error ? error.message : "复制失败，请重试");
  } finally {
    pending.value = false;
  }
}
</script>
