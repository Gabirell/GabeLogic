-- Made from this entity's Logic graph.

function on_reaction(self, what, started, info)
    -- Foot lands near
    if what == "step" and started then
        local s1 = gabe._entities["#7" --[[Thing 7]]]
        if s1 then
            local dx1, dz1 = info.x - s1.x, info.z - s1.z
            if math.sqrt(dx1 * dx1 + dz1 * dz1) <= 0.4 and math.abs(info.y - s1.y) <= 0.6 then
            end
        end
    end
end
