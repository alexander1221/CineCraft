"""Windows. Только функциональная часть Linux-сценариев, без проверки seccomp."""
import asyncio
import sys
from pathlib import Path

sys.path.insert(0, str(Path("tools").resolve()))
import acceptance
import scene_core

if not __debug__:
    raise RuntimeError("Нужны включённые проверки assert")
for module in (acceptance, scene_core):
    # Штатный итог включает EPERM, который проверяет только Linux-точка входа.
    module.print = lambda *args, **kwargs: print(*args, **kwargs) if "file" in kwargs else None
    asyncio.run(module.main())
    print(module.__name__, "PASS (без проверки seccomp)")
