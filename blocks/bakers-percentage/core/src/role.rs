//! What an ingredient counts as. Only complete names from the lists below are known. Any other name needs
//! a mark, so that a flour or a water that the tool does not know cannot drop out of the percentages.
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Flour,
    Water,
    /// Marked by the user: the full weight counts as water.
    Liquid,
    Starter,
    Other,
}

impl Role {
    pub fn from_mark(mark: &str) -> Option<Role> {
        Some(match mark {
            "flour" => Role::Flour,
            "liquid" | "water" => Role::Liquid,
            "starter" => Role::Starter,
            "other" => Role::Other,
            _ => return None,
        })
    }

    pub fn is_wet(self) -> bool {
        matches!(self, Role::Water | Role::Liquid)
    }
}

pub const MARKS: &str = "(flour), (water), (starter) or (other)";

pub const STARTER_FORM: &str = "Write a starter as its amount, then \"at\" and its hydration, such as starter 300 g at 100% or starter 20% at 100%.";

const FLOURS: &str = "flour, white flour, plain flour, all purpose flour, ap flour, bread flour, white bread flour, strong flour, strong white flour, strong bread flour, strong white bread flour, \
    unbleached flour, unbleached bread flour, unbleached all purpose flour, high gluten flour, high protein flour, high extraction flour, pizza flour, cake flour, pastry flour, self raising flour, self rising flour, \
    wheat flour, whole wheat flour, whole wheat bread flour, white whole wheat flour, whole wheat, wholewheat flour, wholewheat, wholemeal flour, wholemeal bread flour, strong wholemeal flour, wholemeal, \
    whole grain flour, wholegrain flour, rye flour, whole rye flour, whole grain rye flour, wholemeal rye flour, dark rye flour, medium rye flour, light rye flour, white rye flour, rye, dark rye, light rye, \
    spelt flour, whole spelt flour, wholemeal spelt flour, white spelt flour, spelt, einkorn flour, einkorn, emmer flour, emmer, kamut flour, kamut, khorasan flour, durum flour, durum wheat flour, \
    semolina flour, semolina, semola flour, semola, semola rimacinata, manitoba flour, manitoba, atta flour, atta, maida flour, maida, 00 flour, 00, flour 00, tipo 00, tipo 00 flour, type 00 flour, tipo 0 flour, tipo 1 flour, \
    type 405 flour, type 550 flour, type 812 flour, type 1050 flour, flour type 405, flour type 550, flour type 812, flour type 1050, t45 flour, t55 flour, t65 flour, t80 flour, t110 flour, t150 flour, \
    flour t45, flour t55, flour t65, flour t80, flour t110, flour t150, barley flour, oat flour, rice flour, brown rice flour, buckwheat flour, millet flour, sorghum flour, teff flour";

const WATERS: &str = "water, warm water, lukewarm water, tepid water, hot water, boiling water, cool water, cold water, ice cold water, iced water, ice water, room temperature water, tap water, filtered water, bottled water, \
    extra water, remaining water, reserved water, hydration";

/// Equal weights of flour and water, unless the user gives a hydration.
const STARTERS: &str = "starter, sourdough starter, sourdough, sourdough culture, sourdough discard, starter discard, active starter, active sourdough starter, ripe starter, ripe sourdough starter, mature starter, \
    fed starter, liquid starter, rye starter, rye sourdough starter, rye sourdough, wheat starter, whole wheat starter, white starter, levain, liquid levain, ripe levain, rye levain, leaven, poolish";

/// Their hydration differs too much to assume 100%.
const STIFF_STARTERS: &str = "biga, sponge, preferment, stiff starter, stiff sourdough starter, stiff sourdough, stiff levain, firm starter, firm levain, lievito madre, pasta madre";

/// Not counted in the hydration, which some people expect, so there is a note.
const MOIST: &str = "milk, whole milk, skim milk, skimmed milk, warm milk, lukewarm milk, cold milk, buttermilk, oat milk, almond milk, soy milk, soya milk, coconut milk, cream, heavy cream, double cream, whipping cream, sour cream, \
    creme fraiche, crème fraîche, cream cheese, yogurt, yoghurt, greek yogurt, greek yoghurt, plain yogurt, plain yoghurt, kefir, whey, ricotta, quark, skyr, egg, whole egg, large egg, beaten egg, egg yolk, egg white, yolk, \
    butter, unsalted butter, salted butter, soft butter, softened butter, melted butter, cold butter, margarine, oil, olive oil, extra virgin olive oil, vegetable oil, sunflower oil, rapeseed oil, canola oil, coconut oil, sesame oil, \
    honey, maple syrup, golden syrup, corn syrup, agave syrup, malt syrup, barley malt syrup, malt extract, molasses, treacle, beer, wine, cider, coffee, vinegar, juice, orange juice, lemon juice, apple juice, \
    mashed potato, pumpkin puree, pumpkin purée";

const DRY: &str = "salt, fine salt, sea salt, fine sea salt, table salt, kosher salt, yeast, dry yeast, dried yeast, instant yeast, instant dry yeast, active dry yeast, fast action yeast, fast action dried yeast, rapid rise yeast, \
    fresh yeast, bakers yeast, commercial yeast, sugar, white sugar, brown sugar, caster sugar, granulated sugar, cane sugar, icing sugar, powdered sugar, dextrose, malt, malt powder, barley malt, barley malt powder, \
    diastatic malt, diastatic malt powder, milk powder, skimmed milk powder, skim milk powder, dry milk, nonfat dry milk, dried milk, milk solids, lard, ghee, shortening, seed, mixed seed, sesame seed, sesame, sunflower seed, \
    pumpkin seed, poppy seed, flax seed, flaxseed, linseed, chia seed, caraway seed, fennel seed, nut, walnut, pecan, almond, hazelnut, pistachio, raisin, sultana, currant, cranberry, dried cranberry, dried fruit, date, fig, olive, \
    cinnamon, cardamom, nutmeg, garlic, garlic powder, onion, rosemary, oregano, thyme, basil, herb, dried herb, spice, black pepper, orange zest, lemon zest, cheese, cheddar, parmesan, chocolate, chocolate chip, cocoa, cocoa powder, \
    baking powder, baking soda, bicarbonate of soda, ascorbic acid, bread improver, dough conditioner, lecithin";

pub fn words(name: &str) -> Vec<String> {
    name.to_lowercase().replace('\'', "").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// Lower case and singular, with single spaces: "All-Purpose Flours" is "all purpose flour".
fn key(name: &str) -> String {
    let singular = |w: String| match w.strip_suffix('s') {
        Some(stem) if stem.len() > 2 && !stem.ends_with('s') => stem.strip_suffix("ie").map_or(stem.to_string(), |s| format!("{s}y")),
        _ => w,
    };
    words(name).into_iter().map(singular).collect::<Vec<_>>().join(" ")
}

fn listed(name: &str, list: &str) -> bool {
    let name = key(name);
    list.split(',').any(|known| key(known) == name)
}

/// The role of a complete name, or None if it is on no list.
pub fn by_name(name: &str) -> Option<Role> {
    [(FLOURS, Role::Flour), (WATERS, Role::Water), (STARTERS, Role::Starter), (STIFF_STARTERS, Role::Starter), (MOIST, Role::Other), (DRY, Role::Other)]
        .into_iter()
        .find(|(list, _)| listed(name, list))
        .map(|(_, role)| role)
}

#[cfg(test)]
pub fn all_names() -> Vec<String> {
    [FLOURS, WATERS, STARTERS, STIFF_STARTERS, MOIST, DRY].iter().flat_map(|l| l.split(',')).map(key).collect()
}

/// True if the hydration of this starter must be given.
pub fn needs_hydration(name: &str) -> bool {
    !listed(name, STARTERS)
}

/// Ingredients that people may expect in the hydration.
pub fn is_moist(name: &str) -> bool {
    listed(name, MOIST)
}

pub fn unknown(shown: &str, name: &str) -> String {
    format!(
        "\"{shown}\": the tool does not know the name \"{name}\" and does not guess what it is. Correct the spelling, or write behind the name what it is: {name} (flour), {name} (water), {name} (starter) for a mix of flour and water, or {name} (other) for anything else. Leave out totals, titles and flour for dusting."
    )
}
