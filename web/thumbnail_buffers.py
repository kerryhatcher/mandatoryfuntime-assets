"""Manage the GPU resources owned by one thumbnail draw."""

from contextlib import ExitStack


def render_rgba(ctx, program, vertices, dimensions):
    with ExitStack() as cleanup:
        # ModernGL releases the framebuffer separately from its attachments.
        color = ctx.renderbuffer(dimensions, components=4)
        cleanup.callback(color.release)
        depth = ctx.depth_renderbuffer(dimensions)
        cleanup.callback(depth.release)
        frame = ctx.framebuffer(color, depth)
        cleanup.callback(frame.release)
        frame.use()
        frame.clear()

        buffer = ctx.buffer(vertices)
        cleanup.callback(buffer.release)
        vao = ctx.simple_vertex_array(program, buffer, "position", "rgb")
        cleanup.callback(vao.release)
        vao.render()
        return frame.read(components=4)
