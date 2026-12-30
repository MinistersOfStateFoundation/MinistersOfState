#![forbid(unsafe_code)]

use mos_data::StateDefinition;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 16th Finance Commission horizontal devolution weight vector (auto-normalized to `1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FinanceCommissionWeights {
    pub income_distance: f64,
    pub population: f64,
    pub area: f64,
    pub forest_ecology: f64,
    pub demographic_perf: f64,
    pub tax_effort: f64,
}

impl Default for FinanceCommissionWeights {
    fn default() -> Self {
        Self {
            income_distance: 0.45,
            population: 0.15,
            area: 0.15,
            forest_ecology: 0.10,
            demographic_perf: 0.125,
            tax_effort: 0.025,
        }
    }
}

/// Tunable 16th Finance Commission horizontal devolution slider axes (rebalanced against Income Distance).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FcWeightAxis {
    DemographicPerf,
    ForestEcology,
    TaxEffort,
}

impl FcWeightAxis {
    pub fn label(self) -> &'static str {
        match self {
            Self::DemographicPerf => "Demographic Performance",
            Self::ForestEcology => "Forest & Ecology",
            Self::TaxEffort => "Tax & Fiscal Effort",
        }
    }
}

impl FinanceCommissionWeights {
    pub fn normalized(&self) -> Self {
        let sum = (self.income_distance
            + self.population
            + self.area
            + self.forest_ecology
            + self.demographic_perf
            + self.tax_effort)
            .max(1e-9);
        Self {
            income_distance: self.income_distance / sum,
            population: self.population / sum,
            area: self.area / sum,
            forest_ecology: self.forest_ecology / sum,
            demographic_perf: self.demographic_perf / sum,
            tax_effort: self.tax_effort / sum,
        }
    }

    /// Shifts weight from `income_distance` toward `demographic_perf` (clamped to valid constitutional bounds).
    pub fn rebalance_demographic_vs_income(&mut self, delta_dem: f64) {
        self.adjust_axis_vs_income(FcWeightAxis::DemographicPerf, delta_dem);
    }

    /// Shifts weight between `axis` and `income_distance` inside constitutional bounds and re-normalizes to `1.0`.
    pub fn adjust_axis_vs_income(&mut self, axis: FcWeightAxis, delta: f64) {
        let clamped = delta.clamp(-0.10, 0.20);
        let (slot, min_v, max_v) = match axis {
            FcWeightAxis::DemographicPerf => (&mut self.demographic_perf, 0.05, 0.35),
            FcWeightAxis::ForestEcology => (&mut self.forest_ecology, 0.04, 0.25),
            FcWeightAxis::TaxEffort => (&mut self.tax_effort, 0.01, 0.20),
        };
        let new_val = (*slot + clamped).clamp(min_v, max_v);
        let applied = new_val - *slot;
        *slot = new_val;
        self.income_distance = (self.income_distance - applied).clamp(0.18, 0.55);
        *self = self.normalized();
    }
}

/// Computes exact Finance Commission horizontal devolution shares across the 8 non-UT States (`sum = 1.0`).
pub fn compute_horizontal_devolution(
    states: &[StateDefinition],
    weights: &FinanceCommissionWeights,
) -> BTreeMap<String, f64> {
    let w = weights.normalized();
    let eligible: Vec<&StateDefinition> = states.iter().filter(|s| !s.is_union_territory).collect();
    if eligible.is_empty() {
        return BTreeMap::new();
    }

    // Benchmark income ceiling slightly above highest state so top state retains positive non-zero baseline
    let y_max = eligible
        .iter()
        .map(|s| s.gsdp_per_capita_index)
        .fold(0.0_f64, f64::max)
        * 1.08;

    let raw_inc: Vec<f64> = eligible
        .iter()
        .map(|s| ((y_max - s.gsdp_per_capita_index).max(0.01)) * s.population_weight)
        .collect();
    let sum_inc: f64 = raw_inc.iter().sum::<f64>().max(1e-9);

    let mut shares = BTreeMap::new();
    let mut total = 0.0;
    for (s, &ri) in eligible.iter().zip(raw_inc.iter()) {
        let inc_share = ri / sum_inc;
        let share = w.income_distance * inc_share
            + w.population * s.population_weight
            + w.area * s.area_weight
            + w.forest_ecology * s.forest_ecology_weight
            + w.demographic_perf * s.demographic_perf_weight
            + w.tax_effort * s.tax_effort_weight;
        shares.insert(s.id.clone(), share);
        total += share;
    }

    if total > 1e-9 {
        for val in shares.values_mut() {
            *val /= total;
        }
    }
    shares
}

/// Quarterly Union macroeconomic and fiscal balance sheet (all rupee amounts in ₹ Lakh Crore).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnionFiscalState {
    pub gdp_lakh_cr: f64,
    pub gdp_growth_pct: f64,
    pub real_wage_growth_pct: f64,
    pub cpi_inflation_pct: f64,
    pub crude_usd_per_bbl: f64,
    pub fuel_excise_rs_per_litre: f64,
    /// Vertical devolution ratio recommended by Finance Commission (`0.41` default).
    pub vertical_devolution_alpha: f64,
    /// Non-shareable cess & surcharge share of gross tax revenue (`0.183` = 18.3% initial tension).
    pub cess_share_of_gross_tax: f64,
    pub union_debt_lakh_cr: f64,
    pub off_budget_borrowing_lakh_cr: f64,
    pub sovereign_yield_pct: f64,
    pub quarterly_gross_tax_lakh_cr: f64,
    pub quarterly_divisible_pool_lakh_cr: f64,
    pub quarterly_devolved_to_states_lakh_cr: f64,
    pub quarterly_expenditure_lakh_cr: f64,
    pub interest_to_revenue_pct: f64,
    pub fc_weights: FinanceCommissionWeights,
}

impl Default for UnionFiscalState {
    fn default() -> Self {
        let mut s = Self {
            gdp_lakh_cr: 330.0,
            gdp_growth_pct: 6.8,
            real_wage_growth_pct: 2.1,
            cpi_inflation_pct: 4.9,
            crude_usd_per_bbl: 72.0,
            fuel_excise_rs_per_litre: 19.90,
            vertical_devolution_alpha: 0.41,
            cess_share_of_gross_tax: 0.183,
            union_debt_lakh_cr: 182.8,
            off_budget_borrowing_lakh_cr: 4.2,
            sovereign_yield_pct: 7.05,
            quarterly_gross_tax_lakh_cr: 9.80,
            quarterly_divisible_pool_lakh_cr: 7.80,
            quarterly_devolved_to_states_lakh_cr: 3.20,
            quarterly_expenditure_lakh_cr: 11.40,
            interest_to_revenue_pct: 35.4,
            fc_weights: FinanceCommissionWeights::default(),
        };
        s.recompute_derived(74.0);
        s
    }
}

impl UnionFiscalState {
    pub fn union_debt_to_gdp_pct(&self) -> f64 {
        ((self.union_debt_lakh_cr + self.off_budget_borrowing_lakh_cr) / self.gdp_lakh_cr.max(1.0))
            * 100.0
    }

    pub fn retail_petrol_rs_per_litre(&self) -> f64 {
        // Base refinery + dealer + state VAT approximation plus Union excise
        let base_from_crude = 46.0 + (self.crude_usd_per_bbl * 0.40);
        base_from_crude + self.fuel_excise_rs_per_litre
    }

    /// Adjusts fuel excise rate and propagates retail-price CPI & real-wage pass-through.
    pub fn adjust_fuel_excise(&mut self, delta_rs: f64) -> f64 {
        let prev_retail = self.retail_petrol_rs_per_litre().max(1.0);
        self.fuel_excise_rs_per_litre = (self.fuel_excise_rs_per_litre + delta_rs).clamp(6.0, 36.0);
        let new_retail = self.retail_petrol_rs_per_litre();
        let cpi_delta = 0.045 * ((new_retail - prev_retail) / prev_retail) * 100.0;
        self.cpi_inflation_pct = (self.cpi_inflation_pct + cpi_delta).clamp(1.5, 14.0);
        self.real_wage_growth_pct = (self.real_wage_growth_pct - cpi_delta * 0.65).clamp(-4.0, 8.0);
        cpi_delta
    }

    /// Recomputes quarterly tax pools, interest crowding-out, and sovereign yield deterministically.
    pub fn recompute_derived(&mut self, central_bank_trust: f64) {
        let tax_buoyancy = 0.118 + (self.fuel_excise_rs_per_litre - 19.90) * 0.00055;
        self.quarterly_gross_tax_lakh_cr = (self.gdp_lakh_cr * tax_buoyancy) / 4.0;
        let cess_revenue = self.quarterly_gross_tax_lakh_cr * self.cess_share_of_gross_tax;
        let collection_cost = self.quarterly_gross_tax_lakh_cr * 0.018;
        self.quarterly_divisible_pool_lakh_cr =
            (self.quarterly_gross_tax_lakh_cr - cess_revenue - collection_cost).max(0.0);
        self.quarterly_devolved_to_states_lakh_cr =
            self.quarterly_divisible_pool_lakh_cr * self.vertical_devolution_alpha;

        let union_net_rev =
            (self.quarterly_gross_tax_lakh_cr - self.quarterly_devolved_to_states_lakh_cr).max(1.0);
        let debt_ratio = self.union_debt_to_gdp_pct();
        let yield_spread = ((debt_ratio - 50.0).max(0.0) * 0.06)
            + ((70.0 - central_bank_trust).max(0.0) * 0.025);
        self.sovereign_yield_pct = (6.65 + yield_spread).clamp(5.8, 11.5);

        let quarterly_interest = (self.union_debt_lakh_cr * (self.sovereign_yield_pct / 100.0)) / 4.0;
        self.interest_to_revenue_pct = ((quarterly_interest / union_net_rev) * 100.0).clamp(10.0, 68.0);
    }

    /// Advances fiscal stocks by one quarter with social-cohesion GDP multiplier.
    pub fn step_quarter(&mut self, avg_cohesion: f64, central_bank_trust: f64, crude_shock_usd: f64) {
        self.crude_usd_per_bbl = (self.crude_usd_per_bbl + crude_shock_usd).clamp(38.0, 128.0);
        let cohesion_bonus = if avg_cohesion >= 75.0 {
            0.35
        } else if avg_cohesion < 45.0 {
            -0.65
        } else {
            0.0
        };
        let interest_drag = if self.interest_to_revenue_pct > 40.0 {
            -0.45
        } else {
            0.0
        };
        self.gdp_growth_pct = (6.4 + cohesion_bonus + interest_drag - (self.cpi_inflation_pct - 5.0).max(0.0) * 0.15)
            .clamp(1.2, 9.8);
        self.gdp_lakh_cr *= 1.0 + (self.gdp_growth_pct / 400.0);

        self.recompute_derived(central_bank_trust);
        let union_net_rev =
            (self.quarterly_gross_tax_lakh_cr - self.quarterly_devolved_to_states_lakh_cr).max(1.0);
        let deficit = (self.quarterly_expenditure_lakh_cr - union_net_rev).max(0.0);
        self.union_debt_lakh_cr += deficit;
        self.recompute_derived(central_bank_trust);
    }
}
