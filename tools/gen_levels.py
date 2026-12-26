import re, pathlib

# Web data/LevelsRecords.xml (the web original used by game.js).
t = pathlib.Path(__file__).with_name('LevelsRecords.xml').read_bytes().decode('utf-16')
recs = re.findall(r'<record .*?</record>', t, re.S)

HOUSE_NAMES = ["DriedEggs","Cake","FlouryCake","Meat","MeatSpice","MeatPacket","SourCream","Butter","Cheese","Fan","PlumedHat","CarnivalDress"]
KIND_BY_PET = {0:"Chicken",1:"Pig",2:"Cow",3:"Ostrich",4:"Dog",5:"Cat"}
# goal type -> (kind, arg)  kind: 'prod' name, 'money', 'animal' name, 'bear' type
GOAL_MAP = {
    0: ("Money", None), 1: ("Egg", None), 2: ("DriedEggs", None), 3: ("Cake", None),
    4: ("FlouryCake", None), 5: ("Meat", None), 6: ("Sirloin", None), 7: ("Bacon", None),
    8: ("Packet", None), 9: ("Milk", None), 10: ("SourCream", None), 11: ("Butter", None),
    12: ("Cheese", None), 13: ("Plume", None), 14: ("Fan", None), 15: ("PlumedHat", None),
    16: ("CarnivalDress", None), 17: ("ChickenA", None), 18: ("PigA", None), 19: ("CowA", None),
    20: ("OstrichA", None), 21: ("CagedBear", 1), 22: ("CagedBear", 2), 23: ("CagedBear", 3),
    24: ("CagedBear", 4), 25: ("Flour", None), 26: ("MeatPack", None), 27: ("CheeseFerment", None),
    28: ("Hat", None), 29: ("Textile", None),
}
IMPORT_BY_CODE = {16:"Flour",17:"MeatPack",18:"CheeseFerment",19:"Hat",20:"Textile"}

def attr(rec, name, default=0):
    m = re.search(rf'{name}="([\d.]+)"', rec)
    return float(m.group(1)) if m else default

out = []
out.append("// GENERATED from the original LevelsRecords.xml by tools/gen_levels.py")
out.append("// (run the script to regenerate after editing the source data)\n")
out.append("pub static LEVELS90: &[LevelDef90] = &[")

cum_houses = []
cum_animals = {"Chicken"}
cum_imports = []
for i, rec in enumerate(recs):
    money = int(attr(rec, "StartMoney"))
    gold = attr(rec, "GoldTime", 60)
    silver = attr(rec, "SilverTime", gold * 2)
    prize = int(attr(rec, "Prize"))
    sprize = int(attr(rec, "SilverPrize"))
    gprize = int(attr(rec, "GoldPrize"))
    pets = [int(x) for x in re.findall(r'<Pet Type="(\d+)"', rec)]
    goals = [(int(a), int(b)) for a, b in re.findall(r'<goal Type="(\d+)" Val="(\d+)"', rec)]
    # bear schedule: <t Type="bearkind" Time="seconds"/> entries
    bears = []
    bm = re.search(r'<BearTimes>(.*?)</BearTimes>', rec, re.S)
    if bm:
        for bt in re.findall(r'<t [^>]*>', bm.group(1)):
            tm = re.search(r'Time="([\d.]+)"', bt)
            ty = re.search(r'Type="(\d+)"', bt)
            if tm:
                bears.append((float(tm.group(1)), int(ty.group(1)) if ty else 0))
    # pre-placed houses: <h Type="housekind" PosIndex="spot" Upgrade="lvl"/>
    pre_houses = [(HOUSE_NAMES[int(a)], int(b), int(c)) for a, b, c in re.findall(r'<h Type="(\d+)" PosIndex="(\d+)" Upgrade="(\d+)"', rec)]
    # importable products for this level (plane shop)
    am = re.search(r'<AccessProduct>(.*?)</AccessProduct>', rec, re.S)
    level_imports = []
    if am:
        for code in re.findall(r'(?:CritID|Product)="(\d+)"', am.group(1)):
            pn = IMPORT_BY_CODE.get(int(code))
            if pn: level_imports.append(pn)
    # accessibility house unlocks (cumulative campaign progression)
    for cid, val in re.findall(r'<c CritID="(\d+)" Value="(\d+)"', rec):
        hn = HOUSE_NAMES[int(cid)]
        if hn not in cum_houses: cum_houses.append(hn)
    for hn, _, _ in pre_houses:
        if hn not in cum_houses: cum_houses.append(hn)
    # also AccessProduct tags like <AccessProduct><c CritID="16" .../> handled above by regex scan if present
    for p in pets:
        kn = KIND_BY_PET.get(p)
        if kn and kn not in cum_animals: cum_animals.add(kn)
    for gt, _ in goals:
        gname = GOAL_MAP.get(gt, (None, None))[0]
        amap = {"ChickenA":"Chicken","PigA":"Pig","CowA":"Cow","OstrichA":"Ostrich"}
        if gname in amap: cum_animals.add(amap[gname])
    # start pets counts
    from collections import Counter
    cnt = Counter(pets)
    start = ", ".join(f"(Kind::{KIND_BY_PET[k]}, {v})" for k, v in sorted(cnt.items()) if k in KIND_BY_PET)
    goal_strs = []
    for gt, val in goals:
        gname, garg = GOAL_MAP.get(gt, ("Egg", None))
        if gname == "Money":
            goal_strs.append(f"(GoalKind::Money, {val})")
        elif gname.endswith("A"):
            goal_strs.append(f"(GoalKind::Animals(Kind::{gname[:-1]}), {val})")
        elif gname == "CagedBear":
            goal_strs.append(f"(GoalKind::CagedBear({garg}), {val})")
        else:
            goal_strs.append(f"(GoalKind::Prod(Prod::{gname}), {val})")
    def ftime(tm):
        return f"{tm:.0f}.0" if abs(tm - round(tm)) < 1e-9 else f"{tm:.1f}"
    bears_str = ", ".join(f"({ftime(tm)}, {ty})" for tm, ty in bears)
    pre_str = ", ".join(f"(HouseKind::{h}, {pos}, {up})" for h, pos, up in pre_houses)
    houses_str = ", ".join(f"HouseKind::{h}" for h in cum_houses)
    animals_str = ", ".join(f"Kind::{a}" for a in ["Chicken","Pig","Cow","Ostrich","Dog","Cat"] if a in cum_animals)
    imports_str = ", ".join(f"Prod::{p}" for p in level_imports)
    out.append(
        f"    LevelDef90 {{ name: \"Level {i+1}\", money: {money}, start: &[{start}], "
        f"goals: &[{', '.join(goal_strs)}], gold: {gold:.0f}.0, silver: {silver:.0f}.0, "
        f"prize: {prize}, silver_prize: {sprize}, gold_prize: {gprize}, "
        f"houses: &[{houses_str}], houses_pre: &[{pre_str}], animals: &[{animals_str}], bears: &[{bears_str}], imports: &[{imports_str}] }},"
    )
out.append("];\n")

dest = pathlib.Path(r'C:\Users\User\farm2-rust\src\levels.rs')
dest.write_text("\n".join(out), encoding='utf-8')
print("wrote", dest, "levels:", len(recs))
print("\n".join(out[3:8]))
