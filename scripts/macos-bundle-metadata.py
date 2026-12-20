import pathlib
import plistlib
import shutil
import sys

app = pathlib.Path(sys.argv[1])
contents = app / "Contents"
resources = contents / "Resources"
resources.mkdir(parents=True, exist_ok=True)
shutil.copyfile(pathlib.Path("assets/TM-Notes.icns"), resources / "TM-Notes.icns")
plist = contents / "Info.plist"
with plist.open("rb") as f:
    data = plistlib.load(f)
data["CFBundleIconFile"] = "TM-Notes.icns"
data["CFBundleDocumentTypes"] = [{
    "CFBundleTypeName": "Cuaderno T&M Notes",
    "CFBundleTypeRole": "Editor",
    "LSHandlerRank": "Owner",
    "LSItemContentTypes": ["io.github.benjamin0813.tmnotes.notebook"],
    "CFBundleTypeIconFile": "TM-Notes.icns",
}, {
    "CFBundleTypeName": "Markdown T&M Notes",
    "CFBundleTypeRole": "Editor",
    "LSHandlerRank": "Owner",
    "LSItemContentTypes": ["io.github.benjamin0813.tmnotes.markdown"],
    "CFBundleTypeIconFile": "TM-Notes.icns",
}]
data["UTExportedTypeDeclarations"] = [{
    "UTTypeIdentifier": "io.github.benjamin0813.tmnotes.notebook",
    "UTTypeDescription": "Cuaderno T&M Notes",
    "UTTypeConformsTo": ["public.data"],
    "UTTypeTagSpecification": {"public.filename-extension": ["mdfz"]},
}, {
    "UTTypeIdentifier": "io.github.benjamin0813.tmnotes.markdown",
    "UTTypeDescription": "Markdown con imágenes T&M Notes",
    "UTTypeConformsTo": ["public.data"],
    "UTTypeTagSpecification": {"public.filename-extension": ["mdiz"]},
}]
with plist.open("wb") as f:
    plistlib.dump(data, f, sort_keys=False)
