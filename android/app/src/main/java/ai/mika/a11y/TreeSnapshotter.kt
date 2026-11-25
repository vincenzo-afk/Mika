package ai.mika.a11y

import android.graphics.Rect
import android.view.accessibility.AccessibilityNodeInfo

data class RawNodeDto(
    val idx: Int,
    val parent: Int,
    val className: String,
    val packageName: String,
    val text: String?,
    val contentDesc: String?,
    val hint: String?,
    val viewId: String?,
    val bounds: IntArray,
    val clickable: Boolean,
    val longClickable: Boolean,
    val scrollable: Boolean,
    val editable: Boolean,
    val checkable: Boolean,
    val checked: Boolean,
    val enabled: Boolean,
    val focused: Boolean,
    val visible: Boolean,
    val password: Boolean,
)

data class RawUiTreeDto(
    val nodes: List<RawNodeDto>,
    val screenW: Int,
    val screenH: Int,
    val packageName: String,
    val tsMs: Long,
)

/**
 * Flattens an Android [AccessibilityNodeInfo] hierarchy into [RawUiTreeDto] (`docs/06-ui-pruner-spec.md`).
 */
object TreeSnapshotter {
    fun capture(
        root: AccessibilityNodeInfo?,
        screenW: Int,
        screenH: Int,
        tsMs: Long = System.currentTimeMillis(),
    ): RawUiTreeDto? {
        if (root == null) return null
        val out = mutableListOf<RawNodeDto>()
        visit(root, parentIdx = -1, out = out)
        val pkg = root.packageName?.toString().orEmpty()
        return RawUiTreeDto(
            nodes = out,
            screenW = screenW,
            screenH = screenH,
            packageName = pkg,
            tsMs = tsMs,
        )
    }

    private fun visit(
        node: AccessibilityNodeInfo,
        parentIdx: Int,
        out: MutableList<RawNodeDto>,
    ) {
        val myIdx = out.size
        val rect = Rect()
        node.getBoundsInScreen(rect)
        out.add(
            RawNodeDto(
                idx = myIdx,
                parent = parentIdx,
                className = node.className?.toString().orEmpty(),
                packageName = node.packageName?.toString().orEmpty(),
                text = node.text?.toString(),
                contentDesc = node.contentDescription?.toString(),
                hint = node.hintText?.toString(),
                viewId = node.viewIdResourceName,
                bounds = intArrayOf(rect.left, rect.top, rect.right, rect.bottom),
                clickable = node.isClickable,
                longClickable = node.isLongClickable,
                scrollable = node.isScrollable,
                editable = node.isEditable,
                checkable = node.isCheckable,
                checked = node.isChecked,
                enabled = node.isEnabled,
                focused = node.isFocused,
                visible = node.isVisibleToUser,
                password = node.isPassword,
            ),
        )
        for (i in 0 until node.childCount) {
            val child = node.getChild(i) ?: continue
            visit(child, parentIdx = myIdx, out = out)
        }
    }
}

