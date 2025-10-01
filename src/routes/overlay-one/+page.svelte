<script lang="ts">
    import { isDraggingModuleOne } from "../../lib/store";
</script>

<div data-tauri-drag-region={$isDraggingModuleOne} class="overflow-hidden bg-black/20 backdrop-blur-3xl select-none rounded-lg" style="width: 200px; height: 50px;">
    <div class="absolute blur-2xl z-0 " data-tauri-drag-region={$isDraggingModuleOne}>

    </div>
    <div class="relative z-10 text-white text-center grid place-items-center h-full " data-tauri-drag-region={$isDraggingModuleOne}>
        Welcome Chera
    </div>
</div>