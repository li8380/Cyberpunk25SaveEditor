//! UI translations only. Save identifiers and user-entered values are never translated.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    Russian,
    #[default]
    English,
    Chinese,
}
impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Self::Russian => "Русский",
            Self::English => "English",
            Self::Chinese => "简体中文",
        }
    }
    pub fn text(self, text: &str) -> &str {
        for (i, &(ru, en)) in MESSAGES.iter().enumerate() {
            let zh = ZH_MESSAGES[i];
            if text == ru || text == en || text == zh {
                return match self {
                    Self::Russian => ru,
                    Self::English => en,
                    Self::Chinese => zh,
                };
            }
        }
        text
    }
    /// Translate an existing status again when the user changes language.
    pub fn message(self, message: &str) -> String {
        for prefix in [
            "Загружено:",
            "Loaded:",
            "已加载：",
            "Копия сохранена:",
            "Copy saved:",
            "副本已保存：",
            "Сохранение заменено. Резервная копия:",
            "Save replaced. Backup:",
            "存档已替换。备份位置：",
        ] {
            if let Some(detail) = message.strip_prefix(prefix) {
                return format!("{}{}", self.text(prefix), detail);
            }
        }
        self.text(message).to_owned()
    }
}
const MESSAGES:&[(&str,&str)]=&[
    ("Культовое оружие", "Iconic weapons"),
    ("Оружие добавлено (тестовая функция)", "Weapon added (experimental feature)"),
    ("Все предметы", "All items"),
    ("Огнестрельное оружие", "Ranged weapons"),
    ("Оружие ближнего боя", "Melee weapons"),
    ("Модификации и обвесы", "Weapon mods and attachments"),
    ("Боеприпасы", "Ammunition"),
    ("Импланты", "Cyberware"),
    ("Одежда", "Clothing"),
    ("Расходники", "Consumables"),
    ("Компоненты и чертежи", "Components and crafting specs"),
    ("Скрипты", "Quickhacks"),
    ("Мусор", "Junk"),
    ("Прочее", "Other"),
    ("Неизвестные", "Unknown"),
    ("Только культовое", "Iconic only"),
    ("Только квестовые", "Quest items only"),
    ("Культовое", "Iconic"),
    ("Название или ID", "Name or ID"),
    ("Сбросить фильтры", "Reset filters"),
    ("Нет предметов, соответствующих фильтрам", "No items match the filters"),
    ("Предмет / ID", "Item / ID"),
    ("Лимит игры:", "Game limit:"),
    ("Этот уровень превышает стандартный лимит игры. Используйте его только с модом, который повышает соответствующий лимит.", "This level exceeds the standard game limit. Use it only with a mod that raises the corresponding limit."),
    ("Сбросить косметику имплантов?", "Reset cyberware cosmetics?"),
    ("Для выбранной косметики имплантов нет проверенного варианта другого тела. Можно продолжить со стандартной косметикой. Текущие цвета, бренд и другие косметические настройки имплантов будут сброшены. Установленные импланты и их характеристики сохранятся. Изменение можно отменить.", "The selected cyberware cosmetics have no verified counterpart for the other body. You can continue with default cosmetics. Current colors, brand and other cyberware cosmetic settings will be reset. Installed cyberware and its stats will be retained. You can undo this change."),
    ("Отмена", "Cancel"),
    ("Сменить тело и сбросить косметику", "Change body and reset cosmetics"),
    ("Тип тела изменён; косметика имплантов сброшена", "Body changed; cyberware cosmetics reset"),
    ("О нас", "About us"),
    ("Я разработчик из Лимасола, Кипр. Создаю веб-сервисы и инструменты на PHP и Go, развиваю проекты с открытым исходным кодом. В свободное время занимаюсь музыкой.", "I'm a developer based in Limassol, Cyprus. I build web services and tools with PHP and Go, and work on open-source projects. In my spare time, I make music."),
    ("Мои проекты", "My projects"),
    ("Портал с сервисами для повседневных задач.", "A portal with services for everyday tasks."),
    ("Мои проекты с открытым исходным кодом.", "My open-source projects."),
    ("Моя музыка", "My music"),
    ("Благодарности и лицензия", "Credits and license"),
    ("Исправить киберруки", "Repair cyberarm appearance"),
    ("Внешность киберрук исправлена", "Cyberarm appearance repaired"),
    ("Все изменения сохранены", "All changes saved"),
    ("Сохраните изменения перед продолжением.", "Save your changes before continuing."),
    ("Сохранить пресет персонажа", "Save character preset"),
    ("Загрузить пресет персонажа", "Load character preset"),
    ("Пресет персонажа сохранён", "Character preset saved"),
    ("Пресет персонажа загружен", "Character preset loaded"),
    ("Сохранение и загрузка пресетов выполняются кнопками. Загрузка пресета восстанавливает тело, голос и всю внешность.", "Use the buttons to save and load presets. Loading a preset restores body, voice and all appearance settings."),
    ("Заменить сохранение", "Replace save"),
    ("Заменять сейв (копия в old)", "Replace save (backup in old)"),
    ("Сохранение заменено. Резервная копия:", "Save replaced. Backup:"),
    ("Персонаж", "Player"),
    ("Инвентарь", "Inventory"),
    ("Внешность", "Appearance"),
    ("Тип тела", "Body type"),
    ("Тип голоса", "Voice type"),
    ("Мужское", "Male"),
    ("Женское", "Female"),
    ("Мужской", "Masculine"),
    ("Женский", "Feminine"),
    ("Тип тела изменён; внешность сброшена к базовому пресету", "Body type updated; appearance reset to the default preset"),
    ("Тип голоса изменён", "Voice type updated"),
    ("Смена тела сбрасывает настройки внешности к базовому пресету выбранного типа. Голос выбирается независимо. Изменения можно отменить.", "Changing body type resets appearance to the selected body's default preset. Voice is selected independently. Changes can be undone."),
    ("Гараж", "Garage"),
    ("Квестовые флаги", "Quest facts"),
    ("Данные сохранения", "Save information"),
    ("Выберите sav.dat или откройте пример сохранения", "Select sav.dat or open the example save"),
    ("Папка для новой копии сохранения", "Choose a folder for the new save copy"),
    ("Экспорт копии", "Export copy"),
    ("Открыть sav.dat", "Open sav.dat"),
    (" РЕДАКТОР СОХРАНЕНИЯ", " SAVE EDITOR"),
    ("Сохранение", "Save"),
    ("Есть изменения в памяти", "Unexported changes"),
    ("Исходный файл не изменён", "Original file unchanged"),
    ("Экспорт с повторной проверкой", "Export with verification"),
    ("Настройте V под свой стиль игры.", "Build V around your play style."),
    ("АТРИБУТЫ", "ATTRIBUTES"),
    ("УРОВЕНЬ И НАВЫКИ", "LEVEL AND SKILLS"),
    ("ОЧКИ РАЗВИТИЯ", "DEVELOPMENT POINTS"),
    ("Характеристика обновлена", "Player stat updated"),
    ("Характеристики синхронизируются с модификаторами StatsSystem 2.5.", "Stats are synchronized with the StatsSystem 2.5 modifiers."),
    ("Поиск", "Search"),
    ("Баланс изменён", "Balance updated"),
    ("Добавить ресурс", "Add resource"),
    ("Ресурс добавлен", "Resource added"),
    ("Добавление: деньги, компоненты и боеприпасы. Неизвестные предметы показаны по TDBID.", "Add money, crafting components and ammunition. Unknown items are shown by TDBID."),
    ("Предмет / TDBID", "Item / TDBID"),
    ("Количество", "Quantity"),
    ("Квестовый", "Quest item"),
    ("Уникальный", "Unique"),
    ("Количество изменено", "Quantity updated"),
    ("Флаг предмета изменён", "Item flag updated"),
    ("Секретная концовка", "Secret ending"),
    ("Установлен sq032_johnny_friend = 1", "Set sq032_johnny_friend = 1"),
    ("Романтические линии", "Romance options"),
    ("Установлены флаги romanceable", "Romanceable flags set"),
    ("Пресеты меняют флаги доступности; дальнейший сюжет зависит от состояния квестов.", "Presets change availability flags; story outcomes also depend on quest progress."),
    ("Имя нового факта", "New fact name"),
    ("Установить факт", "Set fact"),
    ("Факт установлен", "Fact set"),
    ("Значение флага изменено", "Fact value updated"),
    ("Автомобили и мотоциклы в списке вызова V.", "Cars and motorcycles available in V’s vehicle call list."),
    ("Список транспорта обновлён", "Vehicle list updated"),
    ("Расширенное редактирование записей внешности V.", "Advanced editing of V’s appearance entries."),
    ("Используйте действующие имена ресурсов игры. Визуальный предпросмотр модели не включён.", "Use valid game resource names. A 3D model preview is not included."),
    ("Определение / morph target:", "Definition / morph target:"),
    ("Применить", "Apply"),
    ("Внешность обновлена", "Appearance updated"),
    ("Изменить", "Edit"),
    ("Совместимость проверена на предоставленном сохранении macOS 2.5. Проверка загрузки отредактированной копии в игре выполняется отдельно.", "Compatibility was checked against the supplied macOS 2.5 save. Loading an edited copy in the game requires a separate check."),
    ("Проверить запись и повторное чтение", "Verify write and read-back"),
    ("Структура записанной копии прошла проверку", "Written copy passed structural verification"),
    ("Экспорт флагов JSON", "Export facts as JSON"),
    ("Флаги экспортированы", "Facts exported"),
    ("О ПРОЕКТЕ", "ABOUT"),
    ("Разработал Sergei Peshalov", "Developed by Sergei Peshalov"),
    ("Нативный интерфейс egui. Rust, LZ4, формат REDengine.", "Native egui interface. Rust, LZ4, REDengine format."),
    ("CyberCAT-SimpleGUI · исходный ориентир", "CyberCAT-SimpleGUI · reference project"),
    ("WolvenKit · исследование формата", "WolvenKit · format research"),
    ("GPL-3.0-only. Словари CyberCAT используются по MIT.", "GPL-3.0-only. CyberCAT dictionaries are used under the MIT license."),
    ("Повторить", "Redo"),
    ("Отменить", "Undo"),
    ("ВАШ НОВЫЙ БИЛД НАЧИНАЕТСЯ ЗДЕСЬ", "YOUR NEXT BUILD STARTS HERE"),
    ("Найт-Сити. Ваши правила.", "Night City. Your rules."),
    ("Откройте сохранение Cyberpunk 2077 версии 2.5.", "Open a Cyberpunk 2077 version 2.5 save."),
    ("Характеристики, ресурсы, транспорт, внешность и квестовые флаги.", "Player stats, resources, vehicles, appearance and quest facts."),
    ("Открыть saveExample", "Open saveExample"),
    ("Некоторые разделы недоступны", "Some sections are unavailable"),
    ("Изменения не экспортированы", "Changes have not been exported"),
    ("Экспортируйте копию, чтобы сохранить внесённые изменения.", "Export a copy to save your changes."),
    ("Остаться", "Stay"),
    ("Отбросить изменения", "Discard changes"),
    ("Сила", "Body"),
    ("Реакция", "Reflexes"),
    ("Техника", "Technical Ability"),
    ("Интеллект", "Intelligence"),
    ("Хладнокровие", "Cool"),
    ("Уровень", "Level"),
    ("Репутация", "Street Cred"),
    ("Киллер", "Headhunter"),
    ("Нетраннер", "Netrunner"),
    ("Синоби", "Shinobi"),
    ("Соло", "Solo"),
    ("Инженер", "Engineer"),
    ("Очки атрибутов", "Attribute points"),
    ("Очки способностей", "Perk points"),
    ("Очки развития (Secondary)", "Development points (Secondary)"),
    ("Очки биочипа", "Relic points"),
    ("Инвентарь V", "V’s inventory"),
    ("Тайник", "Stash"),
    ("Загружено:", "Loaded:"),
    ("Копия сохранена:", "Copy saved:"),
    ("ч. в Найт-Сити", "hours in Night City"),
    ("предметов", "items"),
    ("флагов", "facts"),
    ("узлов", "nodes"),
    ("MB на диске", "MB on disk"),
    ("MB распаковано", "MB unpacked"),
    ("Контейнер", "Container"),
    ("Версия сохранения:", "Save version:"),
    ("Версия игры:", "Game version:"),
    ("Ошибка", "Error"),
    ("Пистолеты", "Pistols"),
    ("Револьверы", "Revolvers"),
    ("Дробовики", "Shotguns"),
    ("Пистолеты-пулемёты", "Submachine guns"),
    ("Штурмовые винтовки", "Assault rifles"),
    ("Целевые винтовки", "Precision rifles"),
    ("Снайперские винтовки", "Sniper rifles"),
    ("Катаны", "Katanas"),
    ("Ножи", "Knives"),
    ("Одноручные дубинки", "One-handed clubs"),
    ("Двуручные дубинки", "Two-handed clubs"),
    ("Молоты", "Hammers"),
    ("Клинки", "Blades"),
    ("ТЕСТОВАЯ ФУНКЦИЯ — добавление оружия сейчас проходит испытания.", "EXPERIMENTAL — weapon addition is currently being tested."),
    ("Проверка в игре ещё требуется. Добавление не завершает квест и не открывает его этапы. Совместимость с дальнейшим получением оружия не подтверждена.", "In-game verification is still required. Adding a weapon does not complete a quest or unlock its stages. Compatibility with later story rewards is unverified."),
    ("Тип", "Type"),
    ("Все типы", "All types"),
    ("Название, ID или способ получения", "Name, ID or acquisition"),
    ("Только отсутствующие", "Missing only"),
    ("Ранг нового оружия", "New weapon tier"),
    ("По уровню V (без +)", "V's level (no +)"),
    ("1 — серый", "1 — grey"),
    ("5++ — максимум", "5++ — maximum"),
    ("Ранг и ступень улучшений задаются вместе. Изменение касается только новых копий.", "Tier and upgrade stage are set together. Only new copies are affected."),
    ("Наличие: инвентарь V + тайник. Лимит: 2 для оружия с поддержкой стрельбы с двух рук, 1 для остальных. Новые экземпляры попадают в инвентарь V.", "Ownership: V's inventory + stash. Limit: 2 for dual-wield weapons, 1 for others. New copies go to V's inventory."),
    ("Показано", "Showing"),
    ("С двух рук · до 2", "Dual wield · up to 2"),
    ("Как получить", "How to obtain"),
    ("Всего", "Total"),
    ("Добавить в инвентарь", "Add to inventory"),
    ("Добавить 2", "Add 2"),
    ("Лимит достигнут", "Limit reached"),
    ("Квест после добавления: не проверено", "Quest after addition: unverified"),
    ("Оба варианта делят лимит. Реплики и квест зависят от сюжетных флагов; добавление версии с ИИ не гарантирует разговоры. Флаги не меняются.", "Both variants share the limit. Dialogue and quest behavior depend on story flags; adding the AI version does not guarantee speech. Flags are retained."),
    ("Есть квестовая привязка. Поведение при дальнейшем прохождении нужно проверить в игре.", "Has a quest binding. Behavior during later quest progression needs in-game testing."),
];
pub const ZH_MESSAGES: &[&str] = &[
    "传奇武器",                                                                 // 1 Iconic weapons
    "武器已添加（测试功能）",                                                     // 2 Weapon added (experimental feature)
    "全部物品",                                                                 // 3 All items
    "远程武器",                                                                 // 4 Ranged weapons
    "近战武器",                                                                 // 5 Melee weapons
    "武器配件与改装件",                                                           // 6 Weapon mods and attachments
    "弹药",                                                                     // 7 Ammunition
    "义体",                                                                     // 8 Cyberware
    "服装",                                                                     // 9 Clothing
    "消耗品",                                                                   // 10 Consumables
    "组件与制作规范",                                                             // 11 Components and crafting specs
    "快速破解",                                                                 // 12 Quickhacks
    "杂物",                                                                     // 13 Junk
    "其他",                                                                     // 14 Other
    "未知",                                                                     // 15 Unknown
    "仅传奇",                                                                   // 16 Iconic only
    "仅任务物品",                                                               // 17 Quest items only
    "传奇",                                                                     // 18 Iconic
    "名称或 ID",                                                                // 19 Name or ID
    "重置筛选",                                                                 // 20 Reset filters
    "没有符合筛选条件的物品",                                                     // 21 No items match the filters
    "物品 / ID",                                                                // 22 Item / ID
    "游戏上限：",                                                               // 23 Game limit:
    "该等级超出游戏标准上限，仅可配合提高对应上限的模组使用。",                        // 24 This level exceeds the standard game limit...
    "重置义体外观？",                                                             // 25 Reset cyberware cosmetics?
    "所选义体外观在另一副身体上没有已验证的对应方案。可选择使用默认外观继续。当前颜色、品牌及其他义体外观设置将被重置，已安装义体及其属性会保留，此操作可撤销。", // 26 长提示
    "取消",                                                                     // 27 Cancel
    "更换体型并重置外观",                                                         // 28 Change body and reset cosmetics
    "体型已更改，义体外观已重置",                                                   // 29 Body changed; cyberware cosmetics reset
    "关于我们",                                                                 // 30 About us
    "我是来自塞浦路斯利马索尔的开发者，主要用 PHP 和 Go 开发网络服务与工具，并参与开源项目，业余时间做音乐。", // 31 作者自述
    "我的项目",                                                                 // 32 My projects
    "提供日常事务工具的门户站。",                                                   // 33 A portal with services for everyday tasks.
    "我的开源项目。",                                                             // 34 My open-source projects.
    "我的音乐",                                                                 // 35 My music
    "致谢与许可",                                                               // 36 Credits and license
    "修复义肢外观",                                                             // 37 Repair cyberarm appearance
    "义肢外观已修复",                                                           // 38 Cyberarm appearance repaired
    "所有更改已保存",                                                           // 39 All changes saved
    "请先保存更改再继续。",                                                       // 40 Save your changes before continuing.
    "保存角色预设",                                                             // 41 Save character preset
    "加载角色预设",                                                             // 42 Load character preset
    "角色预设已保存",                                                           // 43 Character preset saved
    "角色预设已加载",                                                           // 44 Character preset loaded
    "通过按钮保存和加载预设。加载预设将恢复体型、声音及全部外观设置。",                   // 45 预设说明
    "替换存档",                                                                 // 46 Replace save
    "替换存档（备份至 old 目录）",                                                 // 47 Replace save (backup in old)
    "存档已替换。备份位置：",                                                     // 48 Save replaced. Backup:
    "角色",                                                                     // 49 Player
    "背包",                                                                     // 50 Inventory
    "外观",                                                                     // 51 Appearance
    "体型",                                                                     // 52 Body type
    "声音类型",                                                                 // 53 Voice type
    "男性",                                                                     // 54 Male
    "女性",                                                                     // 55 Female
    "阳刚",                                                                     // 56 Masculine
    "柔美",                                                                     // 57 Feminine
    "体型已更新，外观已重置为默认预设",                                               // 58 Body type updated; appearance reset...
    "声音类型已更新",                                                             // 59 Voice type updated
    "更换体型会将外观重置为所选体型的默认预设，声音可独立选择，更改可撤销。",                 // 60 换体型提示
    "车库",                                                                     // 61 Garage
    "任务标记",                                                                 // 62 Quest facts
    "存档信息",                                                                 // 63 Save information
    "选择 sav.dat 或打开示例存档",                                                 // 64 Select sav.dat or open the example save
    "选择新存档副本的存放目录",                                                     // 65 Choose a folder for the new save copy
    "导出副本",                                                                 // 66 Export copy
    "打开 sav.dat",                                                             // 67 Open sav.dat
    " 存档编辑器",                                                              // 68 SAVE EDITOR
    "保存",                                                                     // 69 Save
    "存在未导出的更改",                                                           // 70 Unexported changes
    "原始文件未修改",                                                           // 71 Original file unchanged
    "导出并校验",                                                               // 72 Export with verification
    "按你的玩法打造 V。",                                                         // 73 Build V around your play style.
    "属性",                                                                     // 74 ATTRIBUTES
    "等级与技能",                                                               // 75 LEVEL AND SKILLS
    "发展点数",                                                                 // 76 DEVELOPMENT POINTS
    "角色属性已更新",                                                           // 77 Player stat updated
    "属性已与 StatsSystem 2.5 修正器同步。",                                       // 78 Stats are synchronized...
    "搜索",                                                                     // 79 Search
    "余额已更新",                                                               // 80 Balance updated
    "添加资源",                                                                 // 81 Add resource
    "资源已添加",                                                               // 82 Resource added
    "添加金钱、制作组件和弹药。未知物品以 TDBID 显示。",                             // 83 添加资源说明
    "物品 / TDBID",                                                             // 84 Item / TDBID
    "数量",                                                                     // 85 Quantity
    "任务物品",                                                                 // 86 Quest item
    "唯一",                                                                     // 87 Unique
    "数量已更新",                                                               // 88 Quantity updated
    "物品标记已更新",                                                           // 89 Item flag updated
    "隐藏结局",                                                                 // 90 Secret ending
    "已设置 sq032_johnny_friend = 1",                                            // 91 Set sq032_johnny_friend = 1
    "恋爱选项",                                                                 // 92 Romance options
    "已设置可攻略标记",                                                           // 93 Romanceable flags set
    "预设仅更改可攻略标记，后续剧情仍取决于任务进度。",                                 // 94 预设说明
    "新标记名称",                                                               // 95 New fact name
    "设置标记",                                                                 // 96 Set fact
    "标记已设置",                                                               // 97 Fact set
    "标记数值已更新",                                                           // 98 Fact value updated
    "V 的召唤载具列表中的汽车与摩托车。",                                          // 99 载具说明
    "载具列表已更新",                                                           // 100 Vehicle list updated
    "高级编辑 V 的外观条目。",                                                     // 101 外观高级编辑说明
    "请使用有效的游戏资源名称，本工具不含 3D 模型预览。",                              // 102 Use valid game resource names...
    "定义 / 变形目标：",                                                         // 103 Definition / morph target:
    "应用",                                                                     // 104 Apply
    "外观已更新",                                                               // 105 Appearance updated
    "编辑",                                                                     // 106 Edit
    "兼容性已基于提供的 macOS 2.5 存档验证，导出副本能否在游戏内加载需另行确认。",            // 107 兼容性说明
    "校验写入与回读",                                                           // 108 Verify write and read-back
    "写入的副本已通过结构校验",                                                     // 109 Written copy passed structural verification
    "导出标记为 JSON",                                                          // 110 Export facts as JSON
    "标记已导出",                                                               // 111 Facts exported
    "关于",                                                                     // 112 ABOUT
    "由 Sergei Peshalov 开发",                                                  // 113 Developed by Sergei Peshalov
    "原生 egui 界面，Rust 编写，支持 LZ4 与 REDengine 格式。",                     // 114 Native egui interface...
    "CyberCAT-SimpleGUI · 参考项目",                                             // 115 CyberCAT-SimpleGUI · reference project
    "WolvenKit · 格式研究",                                                     // 116 WolvenKit · format research
    "本项目采用 GPL-3.0-only 许可，CyberCAT 词典按 MIT 许可使用。",                   // 117 GPL-3.0-only...
    "重做",                                                                     // 118 Redo
    "撤销",                                                                     // 119 Undo
    "你的下一套配装从这里开始",                                                     // 120 YOUR NEXT BUILD STARTS HERE
    "夜之城，由你定规矩。",                                                       // 121 Night City. Your rules.
    "打开《赛博朋克 2077》2.5 版本的存档。",                                       // 122 Open a Cyberpunk 2077 version 2.5 save.
    "角色属性、资源、载具、外观与任务标记。",                                         // 123 Player stats, resources...
    "打开示例存档",                                                             // 124 Open saveExample
    "部分功能暂不可用",                                                           // 125 Some sections are unavailable
    "更改尚未导出",                                                             // 126 Changes have not been exported
    "导出副本以保存所做更改。",                                                     // 127 Export a copy to save your changes.
    "留在当前页面",                                                             // 128 Stay
    "放弃更改",                                                                 // 129 Discard changes
    "肉体",                                                                     // 130 Body
    "反应",                                                                     // 131 Reflexes
    "技术能力",                                                                 // 132 Technical Ability
    "智力",                                                                     // 133 Intelligence
    "镇定",                                                                     // 134 Cool
    "等级",                                                                     // 135 Level
    "街头声望",                                                                 // 136 Street Cred
    "猎头",                                                                     // 137 Headhunter
    "网络黑客",                                                                 // 138 Netrunner
    "忍者",                                                                     // 139 Shinobi
    "独狼",                                                                     // 140 Solo
    "工程师",                                                                   // 141 Engineer
    "属性点",                                                                   // 142 Attribute points
    "专长点",                                                                   // 143 Perk points
    "发展点数（次要）",                                                           // 144 Development points (Secondary)
    "遗物点数",                                                                 // 145 Relic points
    "V 的背包",                                                                 // 146 V's inventory
    "储物柜",                                                                   // 147 Stash
    "已加载：",                                                                 // 148 Loaded:
    "副本已保存：",                                                             // 149 Copy saved:
    "小时（夜之城）",                                                            // 150 hours in Night City
    "件物品",                                                                   // 151 items
    "条标记",                                                                   // 152 facts
    "个节点",                                                                   // 153 nodes
    "MB（磁盘占用）",                                                            // 154 MB on disk
    "MB（解压后）",                                                              // 155 MB unpacked
    "容器",                                                                     // 156 Container
    "存档版本：",                                                               // 157 Save version:
    "游戏版本：",                                                               // 158 Game version:
    "错误",                                                                     // 159 Error
    "手枪",
    "左轮手枪",
    "霰弹枪",
    "冲锋枪",
    "突击步枪",
    "精确步枪",
    "狙击步枪",
    "太刀",
    "匕首",
    "单手棍棒",
    "双手棍棒",
    "锤子",
    "长刃",
    "测试功能 — 武器添加目前处于试验阶段。",
    "仍需在游戏中验证。添加武器不会完成任务或解锁任务阶段，与后续剧情奖励的兼容性尚未确认。",
    "类型",
    "全部类型",
    "名称、ID 或获取方式",
    "仅显示未拥有",
    "新武器品质",
    "按 V 的等级（无 +）",
    "1 — 灰色",
    "5++ — 最高",
    "品质与强化阶段一并设定，仅影响新添加的副本。",
    "持有统计：V 的背包 + 储物柜。支持双持的武器上限 2 件，其余 1 件。新副本将放入 V 的背包。",
    "显示",
    "双持 · 最多 2 件",
    "获取方式",
    "合计",
    "添加到背包",
    "添加 2 件",
    "已达上限",
    "添加后任务影响：未验证",
    "两个版本共用上限。对话与任务表现取决于剧情标记，添加带 AI 的版本不保证触发对话。剧情标记不会改动。",
    "存在任务关联，后续剧情中的表现需在游戏中另行测试。",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_is_the_startup_default() {
        assert!(Language::default() == Language::English);
    }
    #[test]
    fn switching_retranslates_status_without_touching_paths() {
        let ru = "Загружено: /tmp/Сохранение/sav.dat";
        let en = Language::English.message(ru);
        assert_eq!(en, "Loaded: /tmp/Сохранение/sav.dat");
        assert_eq!(Language::Russian.message(&en), ru);
        assert_eq!(
            Language::Russian.message("Player stat updated"),
            "Характеристика обновлена"
        );
    }
    #[test]
    fn english_catalog_is_complete_and_unambiguous() {
        for (i, &(ru, en)) in MESSAGES.iter().enumerate() {
            assert!(!en.is_empty());
            assert!(
                !en.chars()
                    .any(|c| ('А'..='я').contains(&c) || c == 'ё' || c == 'Ё'),
                "Untranslated: {ru}"
            );
            assert_eq!(Language::Russian.text(en), ru);
            assert_eq!(Language::English.text(ru), en);
            assert!(
                !MESSAGES[..i].iter().any(|(r, e)| *r == ru || *e == en),
                "Duplicate translation: {ru}"
            );
        }
        assert_eq!(Language::English.text("Items.money"), "Items.money");
    }
    #[test]
    fn zh_catalog_matches_upstream() {
        assert_eq!(ZH_MESSAGES.len(), MESSAGES.len());
        for &s in ZH_MESSAGES {
            assert!(!s.is_empty());
        }
        assert_eq!(Language::Chinese.text("Loaded:"), "已加载：");
        assert_eq!(
            Language::English.message("已加载： /tmp/sav.dat"),
            "Loaded: /tmp/sav.dat"
        );
    }
}
