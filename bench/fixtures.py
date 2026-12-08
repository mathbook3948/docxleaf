import datetime
import zipfile

FIXED_TIME = datetime.datetime(2024, 1, 1)
FIXED_ZIP_TIME = (2024, 1, 1, 0, 0, 0)


def save(document, path):
    properties = document.core_properties
    properties.created = FIXED_TIME
    properties.modified = FIXED_TIME
    properties.last_printed = FIXED_TIME
    temporary = path.with_suffix(".tmp")
    document.save(temporary)
    with zipfile.ZipFile(temporary) as source, zipfile.ZipFile(
        path, "w", zipfile.ZIP_DEFLATED
    ) as target:
        for item in source.infolist():
            entry = zipfile.ZipInfo(item.filename, FIXED_ZIP_TIME)
            entry.compress_type = zipfile.ZIP_DEFLATED
            target.writestr(entry, source.read(item))
    temporary.unlink()
