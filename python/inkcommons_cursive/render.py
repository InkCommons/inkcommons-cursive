"""Optional Pillow renderer shared by the preview and title animation."""
from math import ceil, hypot
from PIL import Image, ImageDraw


def masks(points, times_ms, size=(1120, 300), margin=28, *, bounds=None):
    """Yield antialiased ink coverage for increasing playback timestamps.

    Pass shared (left, top, right, bottom) writing coordinates to compare
    several samples at the same scale and baseline.
    """
    if bounds is None:
        bounds = (min(p.x for p in points), min(p.y for p in points),
                  max(p.x for p in points), max(p.y for p in points))
    left, top, right, bottom = bounds
    w, h = right - left, bottom - top
    if margin < 0 or min(size) <= 2 * margin:
        raise ValueError('Insufficient drawing area')
    aa = 4
    scale = min((size[0] - 2*margin) / (w + .07),
                (size[1] - 2*margin) / (h + .07)) * aa
    surface = Image.new('L', (size[0]*aa, size[1]*aa))
    draw = ImageDraw.Draw(surface)
    samples = [((p.x-left-w/2)*scale + surface.width/2,
                (p.y-top-h/2)*scale + surface.height/2,
                max(.65, scale*(.002 + .024*p.pressure))) for p in points]

    def segment(a, b):
        # Overlapping round pen impressions avoid seams at width changes.
        x, y, radius = a
        dx, dy, dr = (end-start for start, end in zip(a, b))
        count = max(1, ceil(hypot(dx, dy) / max(1, min(radius, b[2])*.5)))
        for j in range(count+1):
            t = j/count
            u, v, r = x+dx*t, y+dy*t, radius+dr*t
            draw.ellipse((round(u-r), round(v-r), round(u+r), round(v+r)), 255)

    i, last_time = 1, -1
    for time in times_ms:
        if time < last_time:
            raise ValueError('Playback time must increase')
        last_time = time
        while i < len(points) and points[i].time_ms <= time:
            if points[i].pen_down:
                segment(samples[i-1], samples[i])
            i += 1
        # A partial segment is temporary, so the final mask is independent
        # of frame rate. A pen lift never draws a line between strokes.
        frame = surface
        if i < len(points) and points[i].pen_down and time > points[i-1].time_ms:
            a, b = points[i-1].time_ms, points[i].time_ms
            t = (time-a)/(b-a)
            frame = surface.copy()
            draw = ImageDraw.Draw(frame)
            segment(samples[i-1], tuple(u+(v-u)*t for u,v in zip(samples[i-1], samples[i])))
            draw = ImageDraw.Draw(surface)
        yield frame.resize(size, Image.Resampling.LANCZOS)
